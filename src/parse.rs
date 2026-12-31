//! Turns the models inside agree blocks into [`Shape`]s.
//!
//! Each language agree can read is a [`Grammar`]: a plain table of its name,
//! file extensions, primitive types and parse function, kept in its own
//! module. To add a language, write its module and add its grammar to
//! [`GRAMMARS`].
//!
//! A parse function only reads structure: fields, optional and nullable
//! markers, lists and inline objects. Every named type comes out as
//! [`Type::Ref`] with the name as written, such as "string" or "Address";
//! [`crate::resolve`] then decides what each name means, using the
//! grammar's `primitives` among other things.

use std::collections::{HashMap, HashSet};
use std::path::Path;

use crate::block::{self, Block, Problem};
use crate::schema::{Field, Kind, Shape, Type};

pub mod typescript;

/// Everything agree needs to know to read one language.
pub struct Grammar {
    /// The language's name, for output.
    pub name: &'static str,
    /// Extensions of the files written in it, without the dot.
    pub extensions: &'static [&'static str],
    /// Type names that mean one of agree's built-in types.
    pub primitives: &'static [(&'static str, Type)],
    /// Reads the model in each of blocks, which are all in file, whose
    /// contents are src.
    pub parse: fn(file: &str, src: &str, blocks: &[&Block]) -> Parsed,
}

/// Every language agree can read.
pub const GRAMMARS: &[Grammar] = &[typescript::GRAMMAR];

/// The grammar for file, by its extension, or None if agree can't read that
/// kind of file yet.
pub fn grammar_for(file: &str) -> Option<&'static Grammar> {
    let extension = Path::new(file).extension()?.to_str()?;
    GRAMMARS.iter().find(|g| g.extensions.contains(&extension))
}

/// What a parse function found in one file.
#[derive(Debug, Default)]
pub struct Parsed {
    /// One per block whose model could be read.
    pub shapes: Vec<Shape>,
    /// Things that stop a block being checked, such as a block with no
    /// model in it.
    pub problems: Vec<Problem>,
    /// Parts of a model agree skipped, such as a method in an interface.
    pub warnings: Vec<Problem>,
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
