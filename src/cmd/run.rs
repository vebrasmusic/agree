//! `agree run`: find agree blocks, lint them, read their models and check
//! each against the block it names for drift.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::io::{self, Write};
use std::path::Path;

use anyhow::{Context, bail};
use walkdir::WalkDir;

use crate::block::{self, Block, Problem};
use crate::check::check;
use crate::config::{self, Config, Parse};
use crate::index::Index;
use crate::parse::{Parsed, language_for, read_field_notes};
use crate::resolve::resolve;
use crate::schema::{Field, Kind, Shape, Type};

/// Everything agree found in the project.
pub struct Project {
    pub config: Config,
    /// How many text files were scanned for blocks.
    pub files_scanned: usize,
    pub blocks: Vec<Block>,
}

/// Checks the project in the current directory. With verbose, first prints
/// each file that has blocks, with a tree of each model read from it.
pub fn run(out: &mut impl Write, verbose: bool) -> anyhow::Result<()> {
    let project = load_project(out)?;
    let config = &project.config;
    let models = read_models(config, project.blocks)?;
    let index = &models.index;
    let mut problems = models.problems;
    let mut warnings = models.warnings;
    let checked = check(index, config.check.exact_names);
    problems.extend(checked.problems);
    warnings.extend(checked.warnings);

    if verbose {
        for (file, note) in &models.files {
            writeln!(out, "{file}: {note}")?;
            for shape in index.in_file(file) {
                write_shape(out, shape, models.grammars[&shape.id])?;
            }
        }
    }

    if config.parse.add_unknown_overrides && !models.unknown.is_empty() {
        let names: Vec<String> = models.unknown.into_iter().collect();
        config::add_overrides(Path::new(config::FILE), &names)?;
        writeln!(
            out,
            "Added {} to [overrides] in {}: {}. Set each to \"string\", \"number\" or \"boolean\".",
            count(names.len(), "unknown type"),
            config::FILE,
            names.join(", ")
        )?;
    }
    report(out, config.check.strict, problems, warnings)?;

    write!(
        out,
        "Scanned {} and found {} in {}.",
        count(project.files_scanned, "file"),
        count(index.blocks.len(), "agree block"),
        count(models.files.len(), "file"),
    )?;
    if models.skipped_blocks > 0 {
        write!(
            out,
            " Skipped {} in files agree can't read yet.",
            models.skipped_blocks
        )?;
    }
    write!(out, " Checked {}", count(checked.pairs, "pair"))?;
    if checked.skipped > 0 {
        write!(
            out,
            "; skipped {} where agree can't read one side yet",
            count(checked.skipped, "pair")
        )?;
    }
    writeln!(out, ".")?;
    Ok(())
}

/// The models agree read from a project's blocks.
pub struct Models {
    /// The blocks, and one shape per block whose model could be read, with
    /// every type resolved.
    pub index: Index,
    /// Selected reader for each successfully parsed block.
    pub grammars: HashMap<String, &'static str>,
    pub problems: Vec<Problem>,
    pub warnings: Vec<Problem>,
    /// Types found neither in a block nor in [overrides].
    pub unknown: BTreeSet<String>,
    /// Each file with blocks and how it was read, such as "2 blocks
    /// (TypeScript)".
    pub files: Vec<(String, String)>,
    /// Blocks in files agree can't read yet.
    pub skipped_blocks: usize,
}

/// Parses the model in each of blocks and resolves its types.
pub fn read_models(config: &Config, blocks: Vec<Block>) -> anyhow::Result<Models> {
    let mut parsed = Parsed::default();
    let mut files = Vec::new();
    let mut skipped_blocks = 0;
    {
        // Group blocks by file, since a parser reads a whole file at once.
        let mut by_file: BTreeMap<&str, Vec<&Block>> = BTreeMap::new();
        for b in &blocks {
            by_file.entry(&b.file).or_default().push(b);
        }
        for (file, blocks) in &by_file {
            let blocks_found = count(blocks.len(), "block");
            match language_for(file) {
                Some(language) => {
                    let src = read_source(file)?;
                    let mut found = (language.parse)(file, &src, blocks);
                    let note_problems = read_field_notes(file, &src, &mut found.shapes);
                    found.problems.extend(note_problems);
                    parsed.grammars.extend(found.grammars);
                    parsed.shapes.extend(found.shapes);
                    parsed.problems.extend(found.problems);
                    parsed.warnings.extend(found.warnings);
                    files.push((
                        file.to_string(),
                        format!("{blocks_found} ({})", language.name),
                    ));
                }
                None => {
                    skipped_blocks += blocks.len();
                    files.push((
                        file.to_string(),
                        format!("{blocks_found} (skipped: agree can't read this file type yet)"),
                    ));
                }
            }
        }
    }

    let mut index = Index::new(blocks, parsed.shapes);
    let resolved = resolve(&mut index, &config.overrides);
    let mut problems = parsed.problems;
    problems.extend(resolved.problems);
    let mut warnings = parsed.warnings;
    warnings.extend(resolved.warnings);
    Ok(Models {
        grammars: parsed.grammars,
        index,
        problems,
        warnings,
        unknown: resolved.unknown,
        files,
        skipped_blocks,
    })
}

/// Reads a project file, relative to the current directory.
fn read_source(file: &str) -> anyhow::Result<String> {
    let bytes = fs::read(file).with_context(|| format!("reading {file}"))?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

/// Prints a shape as an indented tree of its fields:
///
/// ```text
///   user.ui: User (line 4, grammar=native)
///   ├── name: string
///   ├── spouse: → User (nullable)
///   └── address: object
///       └── city: string
/// ```
fn write_shape(out: &mut impl Write, shape: &Shape, grammar: &str) -> io::Result<()> {
    writeln!(
        out,
        "  {}: {} (line {}, grammar={grammar})",
        shape.id, shape.name, shape.line
    )?;
    let Kind::Object(fields) = &shape.kind;
    write_fields(out, fields, "  ")
}

/// Prints fields as tree rows under indent, then any inline object's fields
/// beneath their field.
fn write_fields(out: &mut impl Write, fields: &[Field], indent: &str) -> io::Result<()> {
    for (i, field) in fields.iter().enumerate() {
        let is_last = i == fields.len() - 1;
        let (branch, child_indent) = if is_last {
            ("└── ", "    ")
        } else {
            ("├── ", "│   ")
        };
        let mut flags = Vec::new();
        if field.optional {
            flags.push("optional");
        }
        if field.nullable {
            flags.push("nullable");
        }
        if field.skip_flags {
            flags.push("flags not checked");
        }
        let flags = if flags.is_empty() {
            String::new()
        } else {
            format!(" ({})", flags.join(", "))
        };
        writeln!(
            out,
            "{indent}{branch}{}: {}{flags}",
            field.name,
            field.ty.describe()
        )?;
        if let Some(children) = inline_fields(&field.ty) {
            write_fields(out, children, &format!("{indent}{child_indent}"))?;
        }
    }
    Ok(())
}

/// The fields of an inline object type, including one inside a list.
fn inline_fields(ty: &Type) -> Option<&[Field]> {
    match ty {
        Type::Inline(Kind::Object(fields)) => Some(fields),
        Type::List(element) => inline_fields(element),
        _ => None,
    }
}

/// "1 file", "2 files".
fn count(n: usize, noun: &str) -> String {
    if n == 1 {
        format!("1 {noun}")
    } else {
        format!("{n} {noun}s")
    }
}

/// Loads the config, then scans and lints the project. If anything is wrong
/// it prints every problem to out and returns an error.
pub fn load_project(out: &mut impl Write) -> anyhow::Result<Project> {
    let config = config::load(Path::new(config::FILE))?;
    let scanned = scan(Path::new("."), &config.parse)?;
    let mut problems = scanned.problems;
    problems.extend(block::lint(&scanned.blocks));
    problems.extend(
        scanned
            .blocks
            .iter()
            .filter_map(crate::parse::validate_hint),
    );
    let warnings = Vec::new(); // nothing warns yet; drift checks will
    report(out, config.check.strict, problems, warnings)?;
    Ok(Project {
        config,
        files_scanned: scanned.files,
        blocks: scanned.blocks,
    })
}

/// Prints warnings, then problems, each sorted by location. In strict mode
/// warnings are printed and counted as problems. Returns an error if there
/// are any problems.
pub fn report(
    out: &mut impl Write,
    strict: bool,
    mut problems: Vec<Problem>,
    mut warnings: Vec<Problem>,
) -> anyhow::Result<()> {
    let promoted = if strict { warnings.len() } else { 0 };
    if strict {
        problems.append(&mut warnings);
    }
    sort_by_location(&mut problems);
    sort_by_location(&mut warnings);

    for w in &warnings {
        writeln!(out, "{}:{}: warning: {}", w.file, w.line, w.msg)?;
    }
    for p in &problems {
        writeln!(out, "{p}")?;
    }
    if problems.is_empty() {
        return Ok(());
    }
    if promoted > 0 {
        bail!(
            "found {} problem(s), including {promoted} warning(s) that fail because \
             check.strict is on in {}",
            problems.len(),
            config::FILE
        );
    }
    bail!("found {} problem(s)", problems.len())
}

fn sort_by_location(problems: &mut [Problem]) {
    problems.sort_by(|a, b| (&a.file, a.line).cmp(&(&b.file, b.line)));
}

/// What scan found.
struct Scanned {
    /// How many text files were read.
    files: usize,
    blocks: Vec<Block>,
    problems: Vec<Problem>,
}

/// Finds the blocks in every text file under root that isn't in a skipped
/// directory.
fn scan(root: &Path, opts: &Parse) -> anyhow::Result<Scanned> {
    let mut scanned = Scanned {
        files: 0,
        blocks: Vec::new(),
        problems: Vec::new(),
    };
    let skip_dirs = opts.skip_dirs();
    let walker = WalkDir::new(root)
        .sort_by_file_name()
        .into_iter()
        .filter_entry(|e| {
            !(e.depth() > 0 && e.file_type().is_dir() && skip_dirs.matches(&rel(root, e.path())))
        });
    for entry in walker {
        let entry = entry?;
        if !entry.file_type().is_file() {
            continue;
        }
        let src = fs::read(entry.path())
            .with_context(|| format!("reading {}", rel(root, entry.path())))?;
        if is_binary(&src) {
            continue;
        }
        scanned.files += 1;
        let text = String::from_utf8_lossy(&src);
        // Most files have no markers; skip reading them line by line. This
        // looks for "agree", not "agree:", so a marker missing its colon is
        // still found and reported.
        if !text.contains("agree") {
            continue;
        }
        let (b, p) = block::parse(&rel(root, entry.path()), &text);
        scanned.blocks.extend(b);
        scanned.problems.extend(p);
    }
    Ok(scanned)
}

/// The slash-separated path of path relative to root.
fn rel(root: &Path, path: &Path) -> String {
    let rel = path.strip_prefix(root).unwrap_or(path);
    rel.components()
        .map(|c| c.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}

/// Uses the same heuristic as git: a NUL byte near the start.
fn is_binary(src: &[u8]) -> bool {
    src[..src.len().min(8000)].contains(&0)
}

#[cfg(test)]
mod tests;
