//! Native TypeScript interfaces and object type aliases.
use super::{Grammar, Reader, line};
use crate::block::Block;
use crate::schema::{Field, Kind, Shape, Type};
use tree_sitter::Node;

pub(super) const GRAMMAR: Grammar = Grammar {
    name: "native",
    recognizes: |node, _, _| {
        matches!(
            node.kind(),
            "interface_declaration" | "type_alias_declaration"
        )
    },
    read: |reader, block, node| reader.shape(block, node),
};

impl Reader<'_> {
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
