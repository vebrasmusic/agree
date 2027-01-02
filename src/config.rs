//! Loads agree.toml.
//!
//! decode walks the parsed file by hand so it can report every unknown key
//! and wrong type at once, each with its line.

use std::collections::BTreeMap;
use std::fmt;
use std::path::Path;

use anyhow::{Context, anyhow};
use glob::{MatchOptions, Pattern};
use toml::Spanned;
use toml::de::{DeTable, DeValue};

use crate::schema::Type;

/// The name of agree's configuration file.
pub const FILE: &str = "agree.toml";

/// The agree.toml written by `agree init`. It must spell out the same values
/// as [`defaults`]; a test checks this.
pub const TEMPLATE: &str = r#"# Configuration for agree.

[parse]
# Directories agree won't scan, as glob patterns.
# A pattern without a "/" matches a directory name at any depth, e.g. "node_modules".
# A pattern with a "/" matches a path from this file's directory, e.g. "web/dist".
# Add a pattern to skip more; remove one to scan that directory again.
skip_dirs = [
  ".*", # hidden directories, such as .git and .venv
  "node_modules",
  "vendor",
  "__pycache__",
]
# Add each type agree can't resolve to [overrides] as Name = "", so all
# that's left is filling in what it means. Keep [overrides] last in this
# file, since new entries are added to the end.
add_unknown_overrides = true

[check]
# Fail on warnings too, such as a type agree can't resolve.
# Set to false to print warnings, skip what they affect, and carry on.
strict = true
# Fail if agree cannot read one side of a declared comparison.
# Independent of strict. Blocks with no comparison are unaffected.
fail_on_skipped_pairs = false
# Field names are compared after normalizing them to snake_case words, so
# createdAt, CreatedAt and created_at count as the same field. Set to true
# to also require the names to be spelled exactly the same on both sides.
exact_names = false

# Maps a type agree can't resolve to "string", "number" or "boolean".
# Example: Decimal = "number"
# An empty value ("") hasn't been filled in yet, which fails a strict check.
[overrides]
"#;

/// Mirrors the structure of agree.toml.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Config {
    pub parse: Parse,
    pub check: Check,
    /// Type names mapped to what they mean, by name.
    pub overrides: BTreeMap<String, Override>,
}

/// Controls which files agree scans for blocks and how it reads them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Parse {
    pub skip_dirs: Vec<String>,
    /// Whether to add types agree can't resolve to [overrides].
    pub add_unknown_overrides: bool,
}

/// One entry in [overrides], such as `Decimal = "number"`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Override {
    /// What the type means, or None for "", which hasn't been filled in.
    pub ty: Option<Type>,
    /// The entry's line in the config file.
    pub line: usize,
}

/// Controls how agree treats what it finds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Check {
    /// Whether warnings fail the run like errors do.
    pub strict: bool,
    /// Whether a skipped comparison fails the run.
    pub fail_on_skipped_pairs: bool,
    /// Whether matching fields must also be spelled exactly the same, not
    /// just the same once normalized.
    pub exact_names: bool,
}

/// The configuration used for any key a config file leaves out.
pub fn defaults() -> Config {
    Config {
        parse: Parse {
            skip_dirs: vec![
                ".*".to_string(),
                "node_modules".to_string(),
                "vendor".to_string(),
                "__pycache__".to_string(),
            ],
            add_unknown_overrides: true,
        },
        check: Check {
            strict: true,
            fail_on_skipped_pairs: false,
            exact_names: false,
        },
        overrides: BTreeMap::new(),
    }
}

/// One thing wrong with a config file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Problem {
    /// 1-based line, or `None` when the TOML parser couldn't give one.
    pub line: Option<usize>,
    pub msg: String,
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.msg)
    }
}

/// Parses src on top of the defaults and rejects anything agree doesn't
/// understand. Problems are sorted by line.
pub fn decode(src: &str) -> Result<Config, Vec<Problem>> {
    let doc = match DeTable::parse(src) {
        Ok(doc) => doc,
        Err(e) => {
            return Err(vec![Problem {
                line: e.span().map(|span| line_of(src, span.start)),
                msg: e.message().to_string(),
            }]);
        }
    };

    let mut config = defaults();
    let mut problems = Vec::new();
    for (key, value) in doc.get_ref() {
        match key.get_ref().as_ref() {
            "parse" => decode_parse(src, value, &mut config.parse, &mut problems),
            "check" => decode_check(src, value, &mut config.check, &mut problems),
            "overrides" => decode_overrides(src, value, &mut config.overrides, &mut problems),
            other => problems.push(problem(
                src,
                key.span().start,
                format!("unknown key {other:?}"),
            )),
        }
    }

    if config.parse.add_unknown_overrides {
        problems.extend(check_overrides_last(src));
    }

    if problems.is_empty() {
        return Ok(config);
    }
    problems.sort_by_key(|p| p.line);
    Err(problems)
}

/// Reports a table after [overrides], since add_overrides appends entries
/// to the end of the file and they'd land in that table instead.
fn check_overrides_last(src: &str) -> Option<Problem> {
    let lines: Vec<&str> = src.lines().collect();
    let header = lines.iter().position(|l| is_overrides_header(l))?;
    let (n, table) = lines
        .iter()
        .enumerate()
        .skip(header + 1)
        .find(|(_, l)| l.trim_start().starts_with('['))?;
    Some(Problem {
        line: Some(n + 1),
        msg: format!(
            "{} comes after [overrides], which must be the last table so agree can add \
             unknown types to it; move it above [overrides] or set \
             parse.add_unknown_overrides = false",
            table.trim()
        ),
    })
}

/// Whether line is the [overrides] table header, perhaps with a comment.
fn is_overrides_header(line: &str) -> bool {
    let line = line.split('#').next().unwrap_or("").trim();
    line == "[overrides]"
}

/// Adds each of names to [overrides] in the config file at path as an
/// entry that hasn't been filled in, such as `NonEmptySlice = ""`. Adds the
/// [overrides] header first if the file has none.
pub fn add_overrides(path: &Path, names: &[String]) -> anyhow::Result<()> {
    let mut src =
        std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    if !src.is_empty() && !src.ends_with('\n') {
        src.push('\n');
    }
    if !src.lines().any(is_overrides_header) {
        src.push_str("\n[overrides]\n");
    }
    for name in names {
        src.push_str(&format!("{} = \"\"\n", toml_key(name)));
    }
    std::fs::write(path, src).with_context(|| format!("writing {}", path.display()))
}

/// name as a TOML key: bare if it can be, quoted otherwise. A dot must be
/// quoted, or "Foo.Bar" would mean a table Foo with a key Bar. The key is
/// always on one line, even for a type written over several.
fn toml_key(name: &str) -> String {
    let bare = !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
    if bare {
        name.to_string()
    } else if name.chars().any(char::is_control) {
        // toml would write a multi-line string, which can't be a key.
        escaped_string(name)
    } else {
        toml::Value::String(name.to_string()).to_string()
    }
}

/// text as a one-line TOML basic string.
fn escaped_string(text: &str) -> String {
    let mut quoted = String::from("\"");
    for character in text.chars() {
        match character {
            '"' => quoted.push_str("\\\""),
            '\\' => quoted.push_str("\\\\"),
            '\n' => quoted.push_str("\\n"),
            '\r' => quoted.push_str("\\r"),
            '\t' => quoted.push_str("\\t"),
            control if control.is_control() => {
                quoted.push_str(&format!("\\u{:04X}", u32::from(control)));
            }
            other => quoted.push(other),
        }
    }
    quoted.push('"');
    quoted
}

/// Decodes the [parse] table into parse.
fn decode_parse(
    src: &str,
    value: &Spanned<DeValue>,
    parse: &mut Parse,
    problems: &mut Vec<Problem>,
) {
    let DeValue::Table(table) = value.get_ref() else {
        problems.push(wrong_type(src, value, "parse", "a table"));
        return;
    };
    for (key, value) in table {
        match key.get_ref().as_ref() {
            "skip_dirs" => {
                if let Some(skip_dirs) = decode_skip_dirs(src, value, problems) {
                    parse.skip_dirs = skip_dirs; // replaces the defaults, not extends
                }
            }
            "add_unknown_overrides" => match value.get_ref() {
                DeValue::Boolean(add) => parse.add_unknown_overrides = *add,
                _ => problems.push(wrong_type(
                    src,
                    value,
                    "parse.add_unknown_overrides",
                    "a boolean",
                )),
            },
            other => problems.push(problem(
                src,
                key.span().start,
                format!("unknown key \"parse.{other}\""),
            )),
        }
    }
}

/// Decodes parse.skip_dirs, a list of glob patterns. Returns None if the
/// value isn't a list of strings.
fn decode_skip_dirs(
    src: &str,
    value: &Spanned<DeValue>,
    problems: &mut Vec<Problem>,
) -> Option<Vec<String>> {
    let DeValue::Array(items) = value.get_ref() else {
        problems.push(wrong_type(
            src,
            value,
            "parse.skip_dirs",
            "a list of strings",
        ));
        return None;
    };
    let mut skip_dirs = Vec::new();
    for item in items {
        let DeValue::String(pattern) = item.get_ref() else {
            let got = format!("a list containing {}", describe(item.get_ref()));
            problems.push(problem(
                src,
                value.span().start,
                format!("parse.skip_dirs: expected a list of strings, got {got}"),
            ));
            return None;
        };
        if pattern.is_empty() || Pattern::new(pattern).is_err() {
            problems.push(problem(
                src,
                item.span().start,
                format!("parse.skip_dirs: invalid glob {pattern:?}"),
            ));
        }
        skip_dirs.push(pattern.to_string());
    }
    Some(skip_dirs)
}

/// Decodes the [check] table into check.
fn decode_check(
    src: &str,
    value: &Spanned<DeValue>,
    check: &mut Check,
    problems: &mut Vec<Problem>,
) {
    let DeValue::Table(table) = value.get_ref() else {
        problems.push(wrong_type(src, value, "check", "a table"));
        return;
    };
    for (key, value) in table {
        match key.get_ref().as_ref() {
            "strict" => match value.get_ref() {
                DeValue::Boolean(strict) => check.strict = *strict,
                _ => problems.push(wrong_type(src, value, "check.strict", "a boolean")),
            },
            "fail_on_skipped_pairs" => match value.get_ref() {
                DeValue::Boolean(fail) => check.fail_on_skipped_pairs = *fail,
                _ => problems.push(wrong_type(
                    src,
                    value,
                    "check.fail_on_skipped_pairs",
                    "a boolean",
                )),
            },
            "exact_names" => match value.get_ref() {
                DeValue::Boolean(exact) => check.exact_names = *exact,
                _ => problems.push(wrong_type(src, value, "check.exact_names", "a boolean")),
            },
            other => problems.push(problem(
                src,
                key.span().start,
                format!("unknown key \"check.{other}\""),
            )),
        }
    }
}

/// Decodes the [overrides] table, adding each entry to overrides.
fn decode_overrides(
    src: &str,
    value: &Spanned<DeValue>,
    overrides: &mut BTreeMap<String, Override>,
    problems: &mut Vec<Problem>,
) {
    let DeValue::Table(table) = value.get_ref() else {
        problems.push(wrong_type(src, value, "overrides", "a table"));
        return;
    };
    for (key, value) in table {
        let name = key.get_ref().as_ref();
        match value.get_ref() {
            DeValue::String(ty) => {
                let ty = match ty.as_ref() {
                    "" => None,
                    "string" => Some(Type::String),
                    "number" => Some(Type::Number),
                    "boolean" => Some(Type::Boolean),
                    other => {
                        problems.push(problem(
                            src,
                            value.span().start,
                            format!(
                                "overrides.{name}: expected \"string\", \"number\", \"boolean\" \
                                 or \"\" (not filled in yet), got {other:?}"
                            ),
                        ));
                        continue;
                    }
                };
                let line = line_of(src, key.span().start);
                overrides.insert(name.to_string(), Override { ty, line });
            }
            _ => problems.push(wrong_type(
                src,
                value,
                &format!("overrides.{name}"),
                "a string",
            )),
        }
    }
}

/// A problem at byte offset in src.
fn problem(src: &str, offset: usize, msg: String) -> Problem {
    Problem {
        line: Some(line_of(src, offset)),
        msg,
    }
}

/// Reports that the value at key isn't of the wanted type.
fn wrong_type(src: &str, value: &Spanned<DeValue>, key: &str, want: &str) -> Problem {
    let got = describe(value.get_ref());
    problem(
        src,
        value.span().start,
        format!("{key}: expected {want}, got {got}"),
    )
}

/// The 1-based line containing byte offset in src.
fn line_of(src: &str, offset: usize) -> usize {
    src[..offset].matches('\n').count() + 1
}

/// Describes a value's type in TOML terms, e.g. "an integer".
fn describe(v: &DeValue) -> &'static str {
    match v {
        DeValue::String(_) => "a string",
        DeValue::Integer(_) => "an integer",
        DeValue::Float(_) => "a float",
        DeValue::Boolean(_) => "a boolean",
        DeValue::Datetime(d) => match (d.date, d.time) {
            (Some(_), None) => "a date",
            (None, Some(_)) => "a time",
            _ => "a date-time",
        },
        DeValue::Array(_) => "a list",
        DeValue::Table(_) => "a table",
    }
}

/// Reads the config file at path. A missing file is an error, so that a run
/// from the wrong directory doesn't silently scan with the defaults. Problems
/// are reported as "path:line: message", one per line.
pub fn load(path: &Path) -> anyhow::Result<Config> {
    let src = match std::fs::read_to_string(path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Err(anyhow!(
                "{} not found; please run `agree init` to create one",
                path.display()
            ));
        }
        result => result.with_context(|| format!("reading {}", path.display()))?,
    };
    decode(&src).map_err(|problems| {
        let lines: Vec<String> = problems
            .iter()
            .map(|p| match p.line {
                Some(n) => format!("{}:{n}: {p}", path.display()),
                None => format!("{}: {p}", path.display()),
            })
            .collect();
        anyhow!(lines.join("\n"))
    })
}

impl Parse {
    /// The skip_dirs patterns, compiled for matching. Build it once per scan
    /// rather than compiling every pattern for every directory.
    pub fn skip_dirs(&self) -> SkipDirs {
        SkipDirs {
            patterns: self
                .skip_dirs
                .iter()
                // decode rejects invalid patterns, so one can only come from
                // code building a Parse by hand; it's left out.
                .filter_map(|p| Some((Pattern::new(p).ok()?, p.contains('/'))))
                .collect(),
        }
    }

    /// Whether the directory at rel matches a skip_dirs pattern; see
    /// [`SkipDirs::matches`].
    pub fn skip_dir(&self, rel: &str) -> bool {
        self.skip_dirs().matches(rel)
    }
}

/// Compiled skip_dirs patterns, each with whether it contains a slash.
pub struct SkipDirs {
    patterns: Vec<(Pattern, bool)>,
}

impl SkipDirs {
    /// Whether the directory at rel, a slash-separated path relative to the
    /// project root, matches a pattern. Patterns without a slash match the
    /// directory's name at any depth; patterns with one match the whole
    /// path.
    pub fn matches(&self, rel: &str) -> bool {
        let opts = MatchOptions {
            case_sensitive: true,
            require_literal_separator: true,
            require_literal_leading_dot: false,
        };
        let name = rel.rsplit('/').next().unwrap_or(rel);
        self.patterns.iter().any(|(pattern, has_slash)| {
            let target = if *has_slash { rel } else { name };
            pattern.matches_with(target, opts)
        })
    }
}

#[cfg(test)]
mod tests;
