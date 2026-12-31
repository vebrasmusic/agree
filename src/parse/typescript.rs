//! Reads TypeScript interfaces and object type aliases:
//!
//! ```ts
//! interface User { name: string; address?: Address | null }
//! type User = { name: string; address?: Address | null };
//! ```

use tree_sitter::{Node, Parser};

use super::{Grammar, Parsed};
use crate::block::{Block, Problem};
use crate::schema::{Field, Kind, Shape, Type};

pub const GRAMMAR: Grammar = Grammar {
    name: "TypeScript",
    extensions: &["ts", "tsx"],
    primitives: &[
        ("string", Type::String),
        ("Date", Type::String),
        ("number", Type::Number),
        ("boolean", Type::Boolean),
    ],
    parse,
};

fn parse(file: &str, src: &str, blocks: &[&Block]) -> Parsed {
    let language = if file.ends_with(".tsx") {
        tree_sitter_typescript::LANGUAGE_TSX
    } else {
        tree_sitter_typescript::LANGUAGE_TYPESCRIPT
    };
    let mut parser = Parser::new();
    parser
        .set_language(&language.into())
        .expect("the TypeScript grammar is compatible with tree-sitter");
    let tree = parser
        .parse(src, None)
        .expect("parsing without a timeout always returns a tree");

    let mut declarations = Vec::new();
    find_declarations(tree.root_node(), &mut declarations);

    let mut reader = Reader {
        file,
        src,
        parsed: Parsed::default(),
    };
    // Blocks and declarations are both in file order and blocks don't
    // overlap, so one pass down both lists finds each block's declarations.
    let mut blocks = blocks.to_vec();
    blocks.sort_by_key(|b| b.start);
    let mut next = 0;
    for block in blocks {
        while next < declarations.len() && line(declarations[next]) <= block.start {
            next += 1;
        }
        // Declarations strictly between the block's markers.
        let mut inside = Vec::new();
        while next < declarations.len() && line(declarations[next]) < block.end {
            let d = declarations[next];
            if end_line(d) < block.end {
                inside.push(d);
            }
            next += 1;
        }
        match inside.as_slice() {
            [] => reader.problem(
                block.start,
                format!(
                    "block {:?} has no interface or type alias to check",
                    block.id
                ),
            ),
            [declaration] => {
                if let Some(shape) = reader.shape(block, *declaration) {
                    reader.parsed.shapes.push(shape);
                }
            }
            _ => {
                let names: Vec<&str> = inside.iter().map(|d| reader.name(*d)).collect();
                reader.problem(
                    block.start,
                    format!(
                        "block {:?} declares {} models ({}); put each in its own agree block",
                        block.id,
                        names.len(),
                        names.join(", ")
                    ),
                );
            }
        }
    }
    reader.parsed
}

/// Collects every interface and type alias under node.
fn find_declarations<'t>(node: Node<'t>, out: &mut Vec<Node<'t>>) {
    if matches!(
        node.kind(),
        "interface_declaration" | "type_alias_declaration"
    ) {
        out.push(node);
        return;
    }
    let mut cursor = node.walk();
    for child in node.named_children(&mut cursor) {
        find_declarations(child, out);
    }
}

/// The 1-based line node starts on.
fn line(node: Node) -> usize {
    node.start_position().row + 1
}

/// The 1-based line node ends on.
fn end_line(node: Node) -> usize {
    node.end_position().row + 1
}

/// Turns syntax nodes from one file into shapes, collecting what it can't
/// read along the way.
struct Reader<'a> {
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

    /// Reads the interface or type alias declaration in block.
    fn shape(&mut self, block: &Block, declaration: Node) -> Option<Shape> {
        let name = self.name(declaration).to_string();
        if declaration.has_error() {
            self.problem(
                line(declaration),
                format!("{name} has a syntax error, so agree can't read it"),
            );
            return None;
        }
        if let Some(params) = declaration.child_by_field_name("type_parameters") {
            let params = self.text(params).to_string();
            self.warning(
                line(declaration),
                format!("{name}{params} is generic; agree doesn't check type parameters yet"),
            );
        }

        let body = if declaration.kind() == "interface_declaration" {
            let mut cursor = declaration.walk();
            let extends: Vec<Node> = declaration
                .named_children(&mut cursor)
                .filter(|c| c.kind() == "extends_type_clause")
                .collect();
            for clause in extends {
                let clause = self.text(clause).to_string();
                self.warning(
                    line(declaration),
                    format!("{name} {clause}; agree doesn't check inherited fields yet"),
                );
            }
            declaration.child_by_field_name("body")?
        } else {
            let value = declaration.child_by_field_name("value")?;
            if value.kind() != "object_type" {
                let value = self.text(value).to_string();
                self.problem(
                    line(declaration),
                    format!(
                        "type {name} = {value} isn't an object type; agree can only check object types"
                    ),
                );
                return None;
            }
            value
        };

        Some(Shape {
            id: block.id.clone(),
            name,
            file: self.file.to_string(),
            line: line(declaration),
            kind: Kind::Object(self.fields(body)),
        })
    }

    /// Reads the fields of an interface body or object type.
    fn fields(&mut self, body: Node) -> Vec<Field> {
        let mut fields = Vec::new();
        let mut cursor = body.walk();
        let members: Vec<Node> = body.named_children(&mut cursor).collect();
        for member in members {
            match member.kind() {
                "property_signature" => {
                    if let Some(field) = self.field(member) {
                        fields.push(field);
                    }
                }
                "comment" => {}
                _ => {
                    let text = self.text(member).to_string();
                    self.warning(
                        line(member),
                        format!("agree can't check {text:?} yet, so it's skipped"),
                    );
                }
            }
        }
        fields
    }

    /// Reads one property, such as `name?: string | null`.
    fn field(&mut self, property: Node) -> Option<Field> {
        let name_node = property.child_by_field_name("name")?;
        let name = match name_node.kind() {
            "property_identifier" => self.text(name_node),
            // A quoted name, such as "created-at".
            "string" => self.text(name_node).trim_matches(['"', '\'']),
            _ => {
                let name = self.text(name_node).to_string();
                self.warning(
                    line(property),
                    format!("agree can't read the property name {name}, so it's skipped"),
                );
                return None;
            }
        }
        .to_string();

        let mut cursor = property.walk();
        let question_mark = property.children(&mut cursor).any(|c| c.kind() == "?");

        let Some(annotation) = property.child_by_field_name("type") else {
            self.warning(
                line(property),
                format!("{name} has no type, so it's skipped"),
            );
            return None;
        };
        let type_node = annotation.named_child(0)?;
        let flagged = self.flagged_type(type_node);
        Some(Field {
            optional: question_mark || flagged.undefined,
            nullable: flagged.null,
            ..Field::new(&name, flagged.ty, line(property))
        })
    }

    /// Reads a type that may be a union with null or undefined, such as
    /// `Address | null`.
    fn flagged_type(&mut self, node: Node) -> FlaggedType {
        match node.kind() {
            "parenthesized_type" => match node.named_child(0) {
                Some(inner) => self.flagged_type(inner),
                None => FlaggedType::plain(Type::Unknown(self.text(node).to_string())),
            },
            "union_type" => {
                let mut members = Vec::new();
                union_members(node, &mut members);
                let mut flagged = FlaggedType::plain(Type::Unknown(String::new()));
                let mut rest = Vec::new();
                for member in members {
                    match self.text(member) {
                        "null" => flagged.null = true,
                        "undefined" => flagged.undefined = true,
                        _ => rest.push(member),
                    }
                }
                if let [single] = rest.as_slice() {
                    let inner = self.flagged_type(*single);
                    flagged.ty = inner.ty;
                    flagged.null |= inner.null;
                    flagged.undefined |= inner.undefined;
                } else {
                    // A union agree can't represent yet, such as "a" | "b".
                    let texts: Vec<&str> = rest.iter().map(|m| self.text(*m)).collect();
                    flagged.ty = Type::Unknown(texts.join(" | "));
                }
                flagged
            }
            _ => FlaggedType::plain(self.plain_type(node)),
        }
    }

    /// Reads a type that isn't a union.
    fn plain_type(&mut self, node: Node) -> Type {
        match node.kind() {
            "predefined_type" | "type_identifier" | "nested_type_identifier" => {
                Type::Ref(self.text(node).to_string())
            }
            "object_type" => Type::Inline(Kind::Object(self.fields(node))),
            "array_type" => match node.named_child(0) {
                Some(element) => Type::List(Box::new(self.element_type(element))),
                None => Type::Unknown(self.text(node).to_string()),
            },
            "generic_type" => {
                let name = node.child_by_field_name("name").map(|n| self.text(n));
                let args: Vec<Node> = match node.child_by_field_name("type_arguments") {
                    Some(args) => {
                        let mut cursor = args.walk();
                        args.named_children(&mut cursor).collect()
                    }
                    None => Vec::new(),
                };
                match (name, args.as_slice()) {
                    (Some("Array" | "ReadonlyArray"), [element]) => {
                        Type::List(Box::new(self.element_type(*element)))
                    }
                    _ => Type::Unknown(self.text(node).to_string()),
                }
            }
            // readonly string[]
            "readonly_type" => match node.named_child(0) {
                Some(inner) => self.plain_type(inner),
                None => Type::Unknown(self.text(node).to_string()),
            },
            _ => Type::Unknown(self.text(node).to_string()),
        }
    }

    /// Reads the element type of a list. Lists of nullable or optional
    /// elements, such as (string | null)[], can't be represented yet.
    fn element_type(&mut self, node: Node) -> Type {
        let flagged = self.flagged_type(node);
        if flagged.null || flagged.undefined {
            return Type::Unknown(self.text(node).to_string());
        }
        flagged.ty
    }
}

/// A type along with whether a union allowed null or undefined.
struct FlaggedType {
    ty: Type,
    null: bool,
    undefined: bool,
}

impl FlaggedType {
    fn plain(ty: Type) -> FlaggedType {
        FlaggedType {
            ty,
            null: false,
            undefined: false,
        }
    }
}

/// Collects the members of a union, flattening nested unions: A | B | C
/// parses as (A | B) | C.
fn union_members<'t>(node: Node<'t>, out: &mut Vec<Node<'t>>) {
    let mut cursor = node.walk();
    for child in node.named_children(&mut cursor) {
        if child.kind() == "union_type" {
            union_members(child, out);
        } else {
            out.push(child);
        }
    }
}

#[cfg(test)]
mod tests;
