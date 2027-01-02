//! Compares each block with the block it's checked against and reports
//! drift.
//!
//! For each pair, [`Pair::fields`] matches the two field lists by
//! normalized name and applies the pair's mode to decide which fields must
//! exist on each side; [`Pair::types`] compares the types of fields both
//! sides have:
//!
//! - string, number and boolean must be equal;
//! - lists compare their element types;
//! - two inline objects, or an inline object and a named model, compare
//!   their fields with the same mode;
//! - two named models must be in blocks checked against each other, since
//!   that pair compares their fields itself (the link check).
//!
//! Unknown types were already reported by resolve, so they're skipped.

use std::collections::hash_map::Entry;
use std::collections::{BTreeMap, BTreeSet, HashMap};

use crate::block::{Mode, Problem};
use crate::index::Index;
use crate::schema::{Field, Kind, Shape, Type, normalize};

/// What check found.
#[derive(Debug, Default)]
pub struct Checked {
    /// How many pairs of blocks were compared.
    pub pairs: usize,
    /// Pairs skipped because agree couldn't read one side's model, such as
    /// a block in a language it can't parse yet.
    pub skipped: usize,
    /// Unreadable comparisons, promoted to errors in strict mode.
    pub warnings: Vec<Problem>,
    /// One problem per difference found.
    pub problems: Vec<Problem>,
}

/// Compares every block that has an against with that block, using the
/// index's resolved models. With exact_names, fields matched by their
/// normalized names must also be spelled the same.
pub fn check(index: &Index, exact_names: bool) -> Checked {
    let mut checked = Checked::default();
    // Validate each model once, including roots with no comparisons.
    // A lookup by key would silently discard one of two colliding fields.
    let mut ambiguous = BTreeSet::new();
    for shape in &index.shapes {
        let before = checked.problems.len();
        validate_keys(shape, fields_of(shape), "", &mut checked.problems);
        if checked.problems.len() != before {
            ambiguous.insert(shape.id.as_str());
        }
    }

    let used_by = used_by(&index.shapes);
    for block in &index.blocks {
        let (Some(there_id), Some(mode)) = (&block.against, block.mode) else {
            continue;
        };
        let (Some(here), Some(there)) = (index.shape(&block.id), index.shape(there_id)) else {
            checked.warnings.push(Problem {
                file: block.file.clone(),
                line: block.start,
                msg: format!(
                    "skipped pair {} against {there_id}: agree can't read one or both models",
                    block.id
                ),
            });
            checked.skipped += 1;
            continue;
        };
        if ambiguous.contains(here.id.as_str()) || ambiguous.contains(there.id.as_str()) {
            checked.skipped += 1;
            continue;
        }
        checked.pairs += 1;

        let mut pair = Pair {
            here_id: &here.id,
            mode,
            exact_names,
            ignore: block
                .ignore
                .iter()
                .map(|name| normalize_path(name))
                .collect(),
            index,
            problems: Vec::new(),
        };
        pair.fields(
            Place::of(here),
            fields_of(here),
            Place::of(there),
            fields_of(there),
            "",
            "",
        );

        // Drift in a model other models use is worth knowing about there too.
        if let Some(users) = used_by.get(here.id.as_str()) {
            let users: Vec<&str> = users.iter().map(String::as_str).collect();
            for p in &mut pair.problems {
                p.msg
                    .push_str(&format!("\n    used by: {}", users.join(", ")));
            }
        }
        checked.problems.extend(pair.problems);
    }
    checked
}

/// Keys must be unique among siblings, including in inline list elements.
fn validate_keys(shape: &Shape, fields: &[Field], path: &str, problems: &mut Vec<Problem>) {
    let mut seen = HashMap::new();
    for field in fields {
        let name = join(path, &field.name);
        match seen.entry(&field.key) {
            Entry::Vacant(slot) => {
                slot.insert(field);
            }
            Entry::Occupied(slot) => {
                let first = slot.get();
                problems.push(Problem {
                    file: shape.file.clone(),
                    line: field.line,
                    msg: format!(
                        "{}: {name} and {} (line {}) normalize to {}",
                        shape.id,
                        join(path, &first.name),
                        first.line,
                        field.key
                    ),
                });
            }
        }
        let mut ty = &field.ty;
        while let Type::List(element) = ty {
            ty = element;
        }
        if let Type::Inline(Kind::Object(inner)) = ty {
            validate_keys(shape, inner, &name, problems);
        }
    }
}

fn fields_of(shape: &Shape) -> &[Field] {
    let Kind::Object(fields) = &shape.kind;
    fields
}

/// An ignore= entry as a path of normalized names: "Address.zipCode" is
/// "address.zip_code".
fn normalize_path(path: &str) -> String {
    let parts: Vec<String> = path.split('.').map(normalize).collect();
    parts.join(".")
}

fn join(path: &str, name: &str) -> String {
    if path.is_empty() {
        name.to_string()
    } else {
        format!("{path}.{name}")
    }
}

/// For each block id, the fields in other blocks whose type refers to it,
/// such as "user.ui.address".
fn used_by(shapes: &[Shape]) -> BTreeMap<String, BTreeSet<String>> {
    fn walk(
        shape_id: &str,
        fields: &[Field],
        path: &str,
        out: &mut BTreeMap<String, BTreeSet<String>>,
    ) {
        for field in fields {
            let path = join(path, &field.name);
            walk_type(shape_id, &field.ty, &path, out);
        }
    }
    fn walk_type(
        shape_id: &str,
        ty: &Type,
        path: &str,
        out: &mut BTreeMap<String, BTreeSet<String>>,
    ) {
        match ty {
            Type::Ref(id) if id != shape_id => {
                out.entry(id.clone())
                    .or_default()
                    .insert(format!("{shape_id}.{path}"));
            }
            Type::List(element) => walk_type(shape_id, element, path, out),
            Type::Inline(Kind::Object(fields)) => walk(shape_id, fields, path, out),
            _ => {}
        }
    }
    let mut out = BTreeMap::new();
    for shape in shapes {
        walk(&shape.id, fields_of(shape), "", &mut out);
    }
    out
}

/// Where a list of fields being compared was written: the block it's in,
/// and the line of the model or field that holds it.
#[derive(Clone, Copy)]
struct Place<'a> {
    id: &'a str,
    file: &'a str,
    line: usize,
}

impl<'a> Place<'a> {
    fn of(shape: &'a Shape) -> Place<'a> {
        Place {
            id: &shape.id,
            file: &shape.file,
            line: shape.line,
        }
    }

    /// The place of an inline object, which is its field's line.
    fn at(self, field: &Field) -> Place<'a> {
        Place {
            line: field.line,
            ..self
        }
    }
}

/// One block being compared with the block it's checked against.
struct Pair<'a> {
    /// The id of the block with the against, which problems are reported for.
    here_id: &'a str,
    mode: Mode,
    exact_names: bool,
    /// Normalized paths of the fields to skip.
    ignore: BTreeSet<String>,
    index: &'a Index,
    problems: Vec<Problem>,
}

impl<'a> Pair<'a> {
    /// Compares two field lists. key_path is the normalized path to them,
    /// for matching ignore=; path is the same as written, for messages.
    fn fields(
        &mut self,
        here: Place<'a>,
        here_fields: &'a [Field],
        there: Place<'a>,
        there_fields: &'a [Field],
        key_path: &str,
        path: &str,
    ) {
        let there_by_key: HashMap<&str, &Field> =
            there_fields.iter().map(|f| (f.key.as_str(), f)).collect();
        let here_keys: BTreeSet<&str> = here_fields.iter().map(|f| f.key.as_str()).collect();
        let extra_allowed = matches!(self.mode, Mode::Superset | Mode::Partial);
        let missing_allowed = matches!(self.mode, Mode::Subset | Mode::Partial);

        for h in here_fields {
            let key_path = join(key_path, &h.key);
            if self.ignore.contains(&key_path) {
                continue;
            }
            let path = join(path, &h.name);
            match there_by_key.get(h.key.as_str()) {
                Some(t) => self.field(here.at(h), h, there.at(t), t, &key_path, &path),
                None if extra_allowed => {}
                None => self.problem(
                    here.file,
                    h.line,
                    format!(
                        "{path}: not in {} ({}:{}), and {} allows only its fields; remove it, \
                         or list it in ignore=",
                        there.id,
                        there.file,
                        there.line,
                        self.mode_against(there)
                    ),
                ),
            }
        }

        if missing_allowed {
            return;
        }
        for t in there_fields {
            if here_keys.contains(t.key.as_str()) || self.ignore.contains(&join(key_path, &t.key)) {
                continue;
            }
            let path = join(path, &t.name);
            self.problem(
                here.file,
                here.line,
                format!(
                    "{path}: missing, but {} needs it ({}:{}); add it, or list it in ignore=",
                    self.mode_against(there),
                    there.file,
                    t.line
                ),
            );
        }
    }

    /// Compares a field both sides have: its flags, then its type.
    fn field(
        &mut self,
        here: Place<'a>,
        h: &'a Field,
        there: Place<'a>,
        t: &'a Field,
        key_path: &str,
        path: &str,
    ) {
        if self.exact_names && h.name != t.name {
            self.problem(
                here.file,
                h.line,
                format!(
                    "{path}: spelled {:?} here, but {:?} in {} ({}:{}), and check.exact_names is on",
                    h.name, t.name, there.id, there.file, t.line
                ),
            );
        }
        if !h.skip_flags && !t.skip_flags {
            let where_there = format!("in {} ({}:{})", there.id, there.file, t.line);
            if h.optional != t.optional {
                let word = |optional| if optional { "optional" } else { "required" };
                self.problem(
                    here.file,
                    h.line,
                    format!(
                        "{path}: {} here, but {} {where_there}",
                        word(h.optional),
                        word(t.optional)
                    ),
                );
            }
            if h.nullable != t.nullable {
                let word = |nullable| if nullable { "nullable" } else { "not nullable" };
                self.problem(
                    here.file,
                    h.line,
                    format!(
                        "{path}: {} here, but {} {where_there}",
                        word(h.nullable),
                        word(t.nullable)
                    ),
                );
            }
        }
        self.types(here, &h.ty, there, &t.ty, key_path, path);
    }

    /// Compares two types at the same path. here and there are the places
    /// of the fields that have them.
    fn types(
        &mut self,
        here: Place<'a>,
        h: &'a Type,
        there: Place<'a>,
        t: &'a Type,
        key_path: &str,
        path: &str,
    ) {
        match (h, t) {
            (Type::Unknown(_), _) | (_, Type::Unknown(_)) => {}
            (Type::String, Type::String)
            | (Type::Number, Type::Number)
            | (Type::Boolean, Type::Boolean) => {}
            (Type::List(h), Type::List(t)) => self.types(here, h, there, t, key_path, path),
            (Type::Inline(Kind::Object(h)), Type::Inline(Kind::Object(t))) => {
                self.fields(here, h, there, t, key_path, path)
            }
            (Type::Inline(Kind::Object(h)), Type::Ref(id)) => {
                if let Some(shape) = self.index.shape(id) {
                    self.fields(here, h, Place::of(shape), fields_of(shape), key_path, path);
                }
            }
            (Type::Ref(id), Type::Inline(Kind::Object(t))) => {
                if let Some(shape) = self.index.shape(id) {
                    self.fields(Place::of(shape), fields_of(shape), there, t, key_path, path);
                }
            }
            (Type::Ref(a), Type::Ref(b)) => {
                if !self.index.linked(a, b) {
                    self.problem(
                        here.file,
                        here.line,
                        format!(
                            "{path}: → {a} here and → {b} in {} ({}:{}), but {a} isn't checked \
                             against {b}; add against={b} to {a}",
                            there.id, there.file, there.line
                        ),
                    );
                }
            }
            _ => self.problem(
                here.file,
                here.line,
                format!(
                    "{path}: {} here, but {} in {} ({}:{})",
                    h.describe(),
                    t.describe(),
                    there.id,
                    there.file,
                    there.line
                ),
            ),
        }
    }

    /// "total against user.api", for messages.
    fn mode_against(&self, there: Place) -> String {
        format!("{} against {}", self.mode.as_str(), there.id)
    }

    fn problem(&mut self, file: &str, line: usize, msg: String) {
        self.problems.push(Problem {
            file: file.to_string(),
            line,
            msg: format!("{}: {msg}", self.here_id),
        });
    }
}

#[cfg(test)]
mod tests;
