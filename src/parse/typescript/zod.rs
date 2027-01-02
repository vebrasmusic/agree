//! Statically read object schemas from Zod 4 Classic.
use super::Imports;
use super::{Grammar, Reader, line};
use crate::block::Block;
use crate::schema::{Field, Kind, Shape, Type};
use tree_sitter::Node;

pub(super) const GRAMMAR: Grammar = Grammar {
    name: "zod",
    recognizes,
    read,
};

/// A call of the form receiver.method(...).
fn method(node: Node) -> Option<(Node, Node, Node)> {
    if node.kind() != "call_expression" {
        return None;
    }
    let callee = node.child_by_field_name("function")?;
    if callee.kind() != "member_expression" {
        return None;
    }
    Some((
        callee.child_by_field_name("object")?,
        callee.child_by_field_name("property")?,
        node.child_by_field_name("arguments")?,
    ))
}

fn object_constructor(name: &str) -> bool {
    matches!(name, "object" | "strictObject" | "looseObject")
}

fn recognizes(node: Node, src: &str, imports: &Imports) -> bool {
    if node.kind() != "variable_declarator" {
        return false;
    }
    let Some(decl) = node.parent() else {
        return false;
    };
    if decl.child(0).is_none_or(|n| n.kind() != "const") {
        return false;
    }
    // Only module scope: a local variable could shadow the imported binding.
    let Some(parent) = decl.parent() else {
        return false;
    };
    if parent.kind() != "program"
        && !(parent.kind() == "export_statement"
            && parent.parent().is_some_and(|n| n.kind() == "program"))
    {
        return false;
    }
    let Some(mut expr) = node.child_by_field_name("value") else {
        return false;
    };
    while let Some((receiver, property, _)) = method(expr) {
        if receiver.kind() == "identifier" {
            return object_constructor(&src[property.byte_range()])
                && matches!(
                    imports.get(&src[receiver.byte_range()]).copied(),
                    Some(("zod" | "zod/v4", "z" | "*" | "default"))
                );
        }
        expr = receiver;
    }
    false
}

fn read(reader: &mut Reader, block: &Block, node: Node) -> Option<Shape> {
    let value = node.child_by_field_name("value")?;
    let (root, property, args) = method(value)?;
    if node.has_error()
        || node.child_by_field_name("name")?.kind() != "identifier"
        || root.kind() != "identifier"
        || !object_constructor(reader.text(property))
    {
        reader.problem(
            line(node),
            format!("unsupported Zod declaration in block {:?}", block.id),
        );
        return None;
    }
    let api = reader.text(root).to_owned();
    match fields(reader, &api, args) {
        Ok(fields) => Some(Shape {
            id: block.id.clone(),
            name: reader.name(node).into(),
            file: reader.file.into(),
            line: line(node),
            kind: Kind::Object(fields),
        }),
        Err(bad) => {
            reader.problem(
                line(bad),
                format!(
                    "unsupported Zod syntax in block {:?}: {}",
                    block.id,
                    reader.text(bad)
                ),
            );
            None
        }
    }
}

fn first(args: Node) -> Result<Node, Node> {
    let mut c = args.walk();
    args.named_children(&mut c)
        .find(|n| n.kind() != "comment")
        .ok_or(args)
}

fn fields<'t>(reader: &Reader, api: &str, args: Node<'t>) -> Result<Vec<Field>, Node<'t>> {
    let object = first(args)?;
    if object.kind() != "object" {
        return Err(object);
    }
    let mut fields = vec![];
    let mut c = object.walk();
    for member in object.named_children(&mut c) {
        if member.kind() == "comment" {
            continue;
        }
        let (key, value) = match member.kind() {
            "pair" => (
                member.child_by_field_name("key").ok_or(member)?,
                member.child_by_field_name("value").ok_or(member)?,
            ),
            "shorthand_property_identifier" => (member, member),
            _ => return Err(member),
        };
        let name = match key.kind() {
            "property_identifier" | "shorthand_property_identifier" => reader.text(key),
            "string" if !reader.text(key).contains('\\') => {
                reader.text(key).trim_matches(['\'', '"'])
            }
            _ => return Err(key),
        };
        let schema = schema(reader, api, value)?;
        fields.push(Field {
            optional: schema.optional,
            nullable: schema.nullable,
            ..Field::new(name, schema.ty, line(key))
        });
    }
    Ok(fields)
}

struct Schema {
    ty: Type,
    optional: bool,
    nullable: bool,
}

impl Schema {
    fn new(ty: Type) -> Self {
        Self {
            ty,
            optional: false,
            nullable: false,
        }
    }
}

fn schema<'t>(r: &Reader, api: &str, node: Node<'t>) -> Result<Schema, Node<'t>> {
    if matches!(node.kind(), "identifier" | "shorthand_property_identifier") {
        return Ok(Schema::new(Type::Ref(r.text(node).into())));
    }
    let (base, property, args) = method(node).ok_or(node)?;
    let name = r.text(property);
    let constructor = r.text(base) == api;
    if matches!(name, "optional" | "nullable" | "nullish" | "array") {
        let child = if constructor { first(args)? } else { base };
        let mut inner = schema(r, api, child)?;
        if name == "array" {
            // Agree has flags for the field, but none for a list element.
            if inner.optional || inner.nullable {
                return Err(node);
            }
            return Ok(Schema::new(Type::List(Box::new(inner.ty))));
        }
        inner.optional |= name != "nullable";
        inner.nullable |= name != "optional";
        return Ok(inner);
    }
    if constructor {
        let primitive = match name {
            "string" | "email" | "uuid" | "uuidv4" | "uuidv7" | "url" | "httpUrl" | "guid"
            | "cuid" | "cuid2" | "ulid" | "nanoid" | "ipv4" | "ipv6" | "emoji" | "base64"
            | "base64url" | "jwt" | "e164" => "string",
            "number" | "int" | "int32" | "uint32" | "float32" | "float64" => "number",
            "boolean" => "boolean",
            n if object_constructor(n) => {
                return Ok(Schema::new(Type::Inline(Kind::Object(fields(
                    r, api, args,
                )?))));
            }
            _ => return Err(node),
        };
        return Ok(Schema::new(Type::Ref(primitive.into())));
    }
    if base.kind() == "member_expression"
        && base
            .child_by_field_name("object")
            .is_some_and(|n| r.text(n) == api)
        && base
            .child_by_field_name("property")
            .is_some_and(|n| r.text(n) == "iso")
        && matches!(name, "date" | "datetime" | "time" | "duration")
    {
        return Ok(Schema::new(Type::Ref("string".into())));
    }
    // These checks preserve the underlying field type and presence.
    match name {
        "min" | "max" | "length" | "nonempty" | "regex" | "trim" | "positive" | "negative"
        | "nonnegative" | "nonpositive" | "int" | "gt" | "gte" | "lt" | "lte" | "multipleOf"
        | "describe" | "meta" | "startsWith" | "endsWith" | "includes" => schema(r, api, base),
        _ => Err(node),
    }
}
