//! File extensions select a language. Each marked declaration then selects
//! a model grammar within that language, sharing the file's syntax tree.
//! Readers preserve named types as Type::Ref for the resolver.

use std::collections::{HashMap, HashSet};
use std::path::Path;
use tree_sitter::Node;

use crate::block::{self, Block, Problem};
use crate::schema::{Field, Kind, Shape, Type};

pub mod typescript;

/// Everything agree needs to know to read one language.
pub struct Language {
    /// The language's name, for output.
    pub name: &'static str,
    /// Model readers available within this language.
    pub grammars: &'static [Grammar],
    pub extensions: &'static [&'static str],
    /// Type names that mean one of agree's built-in types.
    pub primitives: &'static [(&'static str, Type)],
    /// Reads the model in each of blocks, which are all in file, whose
    /// contents are src.
    pub parse: fn(file: &str, src: &str, blocks: &[&Block]) -> Parsed,
}

/// Local value binding to its module specifier and original export.
pub type Imports<'a> = HashMap<&'a str, (&'a str, &'a str)>;

/// Recognize declarations cheaply before invoking a single model reader.
pub struct Grammar {
    pub name: &'static str,
    pub recognizes: fn(Node, &str, &Imports) -> bool,
    pub read: fn(&mut Reader, &Block, Node) -> Option<Shape>,
}

/// A specific reader takes precedence over native syntax. Multiple specific
/// matches require an explicit choice, independent of registration order.
fn select<'a>(
    matches: impl Iterator<Item = &'a Grammar>,
    hint: Option<&str>,
) -> Result<&'a Grammar, String> {
    let mut native = None;
    let mut specific = None;
    for grammar in matches {
        if let Some(name) = hint {
            if grammar.name == name {
                return Ok(grammar);
            }
        } else if grammar.name == "native" {
            native = Some(grammar);
        } else if specific.replace(grammar).is_some() {
            return Err("ambiguous declaration; specify grammar= on the opening marker".into());
        }
    }
    if let Some(name) = hint {
        return Err(format!("grammar={name} cannot read this declaration"));
    }
    specific
        .or(native)
        .ok_or_else(|| "unsupported declaration".into())
}

/// Validate hints even for commands that only read block markers.
pub fn validate_hint(block: &Block) -> Option<Problem> {
    let hint = block.grammar.as_deref()?;
    let msg = match language_for(&block.file) {
        Some(lang) if lang.grammars.iter().any(|g| g.name == hint) => return None,
        Some(lang) => format!(
            "unknown grammar {hint:?} for {}; expected {}",
            lang.name,
            lang.grammars
                .iter()
                .map(|g| g.name)
                .collect::<Vec<_>>()
                .join(", ")
        ),
        None => format!("grammar={hint} cannot be used with an unsupported file type"),
    };
    Some(Problem {
        file: block.file.clone(),
        line: block.start,
        msg,
    })
}

/// Every language agree can read.
pub const LANGUAGES: &[Language] = &[typescript::LANGUAGE];

/// The language for file, by its extension, or None if agree can't read that
/// kind of file yet.
pub fn language_for(file: &str) -> Option<&'static Language> {
    let extension = Path::new(file).extension()?.to_str()?;
    LANGUAGES.iter().find(|g| g.extensions.contains(&extension))
}

/// What a parse function found in one file.
#[derive(Debug, Default)]
pub struct Parsed {
    /// Selected grammar by block ID, for verbose output.
    pub grammars: HashMap<String, &'static str>,
    /// One per block whose model could be read.
    pub shapes: Vec<Shape>,
    /// Things that stop a block being checked, such as a block with no
    /// model in it.
    pub problems: Vec<Problem>,
    /// Parts of a model agree skipped, such as a method in an interface.
    pub warnings: Vec<Problem>,
}

/// Turns syntax nodes from one file into shapes, collecting what it can't
/// read along the way.
pub struct Reader<'a> {
    file: &'a str,
    src: &'a str,
    parsed: Parsed,
}

impl Reader<'_> {
    fn text(&self, node: Node) -> &str {
        &self.src[node.byte_range()]
    }

    fn name(&self, declaration: Node) -> &str {
        declaration
            .child_by_field_name("name")
            .map_or("?", |n| self.text(n))
    }

    fn problem(&mut self, line: usize, msg: String) {
        self.parsed.problems.push(Problem {
            file: self.file.to_string(),
            line,
            msg,
        });
    }

    fn warning(&mut self, line: usize, msg: String) {
        self.parsed.warnings.push(Problem {
            file: self.file.to_string(),
            line,
            msg,
        });
    }
}

/// Reads the `agree:` comment at the end of a field's line, such as
///
/// ```ts
/// address: Address; // agree: ref=shipping.address.ui skip=flags
/// ```
///
/// into the field's `ref_to` and `skip_flags`, for every field of shapes,
/// which were parsed from src in file. Works for any language, since it
/// only needs each field's line.
pub fn read_field_notes(file: &str, src: &str, shapes: &mut [Shape]) -> Vec<Problem> {
    let lines: Vec<&str> = src.lines().collect();

    // A comment on a line with several fields, such as { lat: number;
    // lng: number }, can't say which field it means.
    let mut fields_on_line: HashMap<usize, usize> = HashMap::new();
    for shape in shapes.iter() {
        let Kind::Object(fields) = &shape.kind;
        count_lines(fields, &mut fields_on_line);
    }

    let mut notes = FieldNotes {
        file,
        lines,
        fields_on_line,
        problems: Vec::new(),
    };
    for shape in shapes.iter_mut() {
        let Kind::Object(fields) = &mut shape.kind;
        notes.read(fields);
    }
    notes.problems
}

fn count_lines(fields: &[Field], counts: &mut HashMap<usize, usize>) {
    for field in fields {
        *counts.entry(field.line).or_default() += 1;
        if let Some(inner) = inline_fields(&field.ty) {
            count_lines(inner, counts);
        }
    }
}

/// The fields of an inline object type, including one inside a list.
fn inline_fields(ty: &Type) -> Option<&[Field]> {
    match ty {
        Type::Inline(Kind::Object(fields)) => Some(fields),
        Type::List(element) => inline_fields(element),
        _ => None,
    }
}

fn inline_fields_mut(ty: &mut Type) -> Option<&mut Vec<Field>> {
    match ty {
        Type::Inline(Kind::Object(fields)) => Some(fields),
        Type::List(element) => inline_fields_mut(element),
        _ => None,
    }
}

struct FieldNotes<'a> {
    file: &'a str,
    lines: Vec<&'a str>,
    fields_on_line: HashMap<usize, usize>,
    problems: Vec<Problem>,
}

impl FieldNotes<'_> {
    fn read(&mut self, fields: &mut [Field]) {
        for field in fields {
            if let Some(args) = self.lines.get(field.line - 1).and_then(|l| note_args(l)) {
                self.apply(field, &args);
            }
            if let Some(inner) = inline_fields_mut(&mut field.ty) {
                self.read(inner);
            }
        }
    }

    fn apply(&mut self, field: &mut Field, args: &[String]) {
        if self.fields_on_line[&field.line] > 1 {
            // Reported once, for the first field on the line.
            if self.problems.iter().all(|p| p.line != field.line) {
                self.problem(
                    field.line,
                    "this agree: comment is on a line with several fields; put the field it's \
                     for on its own line"
                        .into(),
                );
            }
            return;
        }
        let mut seen = HashSet::new();
        for arg in args {
            let Some((key, value)) = arg
                .split_once('=')
                .filter(|(k, v)| !k.is_empty() && !v.is_empty())
            else {
                self.problem(
                    field.line,
                    format!("malformed field note {arg:?}; expected ref=<block id> or skip=flags"),
                );
                continue;
            };
            if !seen.insert(key.to_string()) {
                self.problem(field.line, format!("duplicate key {key:?}"));
                continue;
            }
            match (key, value) {
                ("ref", id) if block::is_id(id) => field.ref_to = Some(id.to_string()),
                ("ref", id) => self.problem(
                    field.line,
                    format!("invalid ref {id:?}; it must be a block id"),
                ),
                ("skip", "flags") => field.skip_flags = true,
                ("skip", other) => self.problem(
                    field.line,
                    format!("unknown skip {other:?}; expected skip=flags"),
                ),
                (other, _) => self.problem(
                    field.line,
                    format!("unknown key {other:?} for a field; expected ref or skip"),
                ),
            }
        }
    }

    fn problem(&mut self, line: usize, msg: String) {
        self.problems.push(Problem {
            file: self.file.to_string(),
            line,
            msg,
        });
    }
}

/// The arguments of an `agree:` comment at the end of line, if it has one.
fn note_args(line: &str) -> Option<Vec<String>> {
    let at = line.find("agree:")?;
    let before = line[..at].trim_end();
    if !block::COMMENT_PREFIXES.iter().any(|p| before.ends_with(p)) {
        return None;
    }
    let mut rest = line[at + "agree:".len()..].trim();
    for suffix in block::COMMENT_SUFFIXES {
        rest = rest.strip_suffix(suffix).unwrap_or(rest).trim_end();
    }
    Some(rest.split_whitespace().map(String::from).collect())
}

#[cfg(test)]
mod tests;
