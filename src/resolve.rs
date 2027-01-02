//! Decides what each type name in the parsed shapes means.
//!
//! A parser leaves every named type as [`Type::Ref`] with the name as
//! written. Each name is looked up in order:
//!
//! 1. the field's own ref=, from a comment such as `// agree: ref=address.ui`;
//! 2. the language's primitives, such as "string";
//! 3. [overrides] in agree.toml;
//! 4. the models declared in agree blocks of the same language, preferring
//!    one in the same file if several share the name.
//!
//! A name found in a block becomes a `Ref` to that block's id. A name found
//! nowhere becomes [`Type::Unknown`], with a warning. Types a parser already
//! gave up on, such as `Record<string, X>`, are `Unknown` from the start and
//! are looked up in [overrides] only.

use std::collections::{BTreeMap, BTreeSet};

use crate::block::Problem;
use crate::config::{self, Override};
use crate::index::Index;
use crate::parse::{Language, language_for};
use crate::schema::{Field, Kind, Type};

/// What couldn't be resolved.
#[derive(Debug, Default)]
pub struct Resolved {
    /// Mistakes in ref=, such as one naming a block that doesn't exist.
    pub problems: Vec<Problem>,
    pub warnings: Vec<Problem>,
    /// Types found neither in a block nor in [overrides], as written.
    pub unknown: BTreeSet<String>,
}

/// Resolves every type name in the index's shapes, in place. Also reports
/// each override that hasn't been filled in, once, at its line in the
/// config file.
pub fn resolve(index: &mut Index, overrides: &BTreeMap<String, Override>) -> Resolved {
    let mut resolver = Resolver {
        overrides,
        resolved: Resolved::default(),
    };

    for (name, o) in overrides {
        if o.ty.is_none() {
            resolver.resolved.warnings.push(Problem {
                file: config::FILE.to_string(),
                line: o.line,
                msg: format!(
                    "override {name:?} hasn't been filled in; set it to \"string\", \"number\" or \"boolean\""
                ),
            });
        }
    }

    for i in 0..index.shapes.len() {
        let shape = &index.shapes[i];
        let site = Site {
            language: language(&shape.file),
            id: shape.id.clone(),
            file: shape.file.clone(),
        };
        // Resolve a copy of the fields, since looking names up reads the
        // index, then put it back.
        let Kind::Object(fields) = &shape.kind;
        let mut fields = fields.clone();
        resolver.fields(index, &site, &mut fields, "");
        index.shapes[i].kind = Kind::Object(fields);
    }
    resolver.resolved
}

/// Whether ty names a model directly or as a list element, which is what a
/// field's ref= can point somewhere else.
fn names_a_model(ty: &Type) -> bool {
    match ty {
        Type::Ref(_) => true,
        Type::List(element) => names_a_model(element),
        _ => false,
    }
}

/// The language of a file that was parsed, which must have one.
fn language(file: &str) -> &'static Language {
    language_for(file).expect("shapes only come from files with a language")
}

/// Where the types being resolved were written.
struct Site {
    language: &'static Language,
    /// The id of the block being resolved.
    id: String,
    file: String,
}

struct Resolver<'a> {
    overrides: &'a BTreeMap<String, Override>,
    resolved: Resolved,
}

impl Resolver<'_> {
    /// Resolves the types of fields, whose names are under path, such as
    /// "address.geo".
    fn fields(&mut self, index: &Index, site: &Site, fields: &mut [Field], path: &str) {
        for field in fields {
            let path = if path.is_empty() {
                field.name.clone()
            } else {
                format!("{path}.{}", field.name)
            };
            let field_ref = field.ref_to.as_deref();
            if field_ref.is_some() && !names_a_model(&field.ty) {
                self.problem(
                    site,
                    field.line,
                    format!(
                        "{path}: ref= needs a field whose type names a model, such as Address or Address[]"
                    ),
                );
            }
            field.ty = self.ty(index, site, field.ty.clone(), &path, field.line, field_ref);
        }
    }

    /// Resolves ty, a field's type. field_ref is the field's ref=, which
    /// applies to names in its own type but not to the fields of an inline
    /// object in it; they have their own.
    fn ty(
        &mut self,
        index: &Index,
        site: &Site,
        ty: Type,
        path: &str,
        line: usize,
        field_ref: Option<&str>,
    ) -> Type {
        match ty {
            Type::String | Type::Number | Type::Boolean => ty,
            Type::List(element) => Type::List(Box::new(
                self.ty(index, site, *element, path, line, field_ref),
            )),
            Type::Inline(Kind::Object(mut fields)) => {
                self.fields(index, site, &mut fields, path);
                Type::Inline(Kind::Object(fields))
            }
            Type::Ref(name) => match field_ref {
                Some(id) => self.field_ref(index, site, id, path, line),
                None => self.name(index, site, &name, path, line),
            },
            Type::Unknown(text) => match self.overrides.get(&text) {
                Some(o) => o.ty.clone().unwrap_or(Type::Unknown(text)),
                None => self.unknown(site, text, path, line),
            },
        }
    }

    /// The block a field's ref= names, which must have a readable model.
    fn field_ref(&mut self, index: &Index, site: &Site, id: &str, path: &str, line: usize) -> Type {
        if index.shape(id).is_some() {
            return Type::Ref(id.to_string());
        }
        let why = if index.block(id).is_some() {
            "has no model agree could read"
        } else {
            "doesn't exist"
        };
        self.problem(
            site,
            line,
            format!("{path}: ref={id}, but block {id:?} {why}"),
        );
        Type::Unknown(id.to_string())
    }

    /// What a type name means, from the primitives, [overrides] or blocks.
    fn name(&mut self, index: &Index, site: &Site, name: &str, path: &str, line: usize) -> Type {
        if let Some((_, ty)) = site.language.primitives.iter().find(|(p, _)| *p == name) {
            return ty.clone();
        }
        if let Some(o) = self.overrides.get(name) {
            // An override that isn't filled in is reported once, by resolve.
            return o.ty.clone().unwrap_or(Type::Unknown(name.to_string()));
        }

        // Models with this name, in the same language.
        let matches: Vec<_> = index
            .named(name)
            .filter(|s| language(&s.file).name == site.language.name)
            .collect();
        let same_file: Vec<_> = matches
            .iter()
            .copied()
            .filter(|s| s.file == site.file)
            .collect();
        match (matches.as_slice(), same_file.as_slice()) {
            ([], _) => self.unknown(site, name.to_string(), path, line),
            ([only], _) | (_, [only]) => Type::Ref(only.id.clone()),
            (all, _) => {
                let places: Vec<String> = all
                    .iter()
                    .map(|s| format!("{} ({}:{})", s.id, s.file, s.line))
                    .collect();
                self.warn(
                    site,
                    line,
                    format!(
                        "{path}: {name:?} matches {} agree blocks: {}; add // agree: ref=<id> to the field to pick one",
                        all.len(),
                        places.join(", ")
                    ),
                );
                Type::Unknown(name.to_string())
            }
        }
    }

    /// Records a type found nowhere.
    fn unknown(&mut self, site: &Site, text: String, path: &str, line: usize) -> Type {
        self.warn(
            site,
            line,
            format!(
                "{path}: unknown type {text:?}; declare it in an agree block or set it in [overrides]"
            ),
        );
        self.resolved.unknown.insert(text.clone());
        Type::Unknown(text)
    }

    fn problem(&mut self, site: &Site, line: usize, msg: String) {
        self.resolved.problems.push(Problem {
            file: site.file.clone(),
            line,
            msg: format!("{}: {msg}", site.id),
        });
    }

    fn warn(&mut self, site: &Site, line: usize, msg: String) {
        self.resolved.warnings.push(Problem {
            file: site.file.clone(),
            line,
            msg: format!("{}: {msg}", site.id),
        });
    }
}

#[cfg(test)]
mod tests;
