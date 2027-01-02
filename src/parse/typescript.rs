//! Parse a TypeScript file once, then dispatch its marked declarations.
mod native;
mod zod;

use super::{Grammar, Imports, Language, Parsed, Reader, select};
use crate::block::Block;
use crate::schema::Type;
use tree_sitter::{Node, Parser};

pub const LANGUAGE: Language = Language {
    grammars: &[native::GRAMMAR, zod::GRAMMAR],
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
    let imports = imports(tree.root_node(), src);
    find_declarations(tree.root_node(), src, &imports, &mut declarations);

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
        while next < declarations.len() && line(declarations[next].0) <= block.start {
            next += 1;
        }
        // Declarations strictly between the block's markers.
        let mut inside = Vec::new();
        while next < declarations.len() && line(declarations[next].0) < block.end {
            let d = &declarations[next];
            if end_line(d.0) < block.end {
                inside.push(d);
            }
            next += 1;
        }
        match inside.as_slice() {
            [] => reader.problem(
                block.start,
                match &block.grammar {
                    Some(name) => format!(
                        "block {:?}: grammar={name} cannot read this declaration",
                        block.id
                    ),
                    None => format!(
                        "block {:?} has no supported model declaration to check",
                        block.id
                    ),
                },
            ),
            [(declaration, candidates)] => {
                let grammar = match select(candidates.iter().copied(), block.grammar.as_deref()) {
                    Ok(grammar) => grammar,
                    Err(msg) => {
                        reader.problem(block.start, format!("block {:?}: {msg}", block.id));
                        continue;
                    }
                };
                if let Some(shape) = (grammar.read)(&mut reader, block, *declaration) {
                    reader
                        .parsed
                        .grammars
                        .insert(block.id.clone(), grammar.name);
                    reader.parsed.shapes.push(shape);
                }
            }
            _ => {
                let names: Vec<&str> = inside.iter().map(|d| reader.name(d.0)).collect();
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

/// Collect candidate declarations in source order.
fn find_declarations<'t>(
    node: Node<'t>,
    src: &str,
    imports: &Imports,
    out: &mut Vec<(Node<'t>, Vec<&'static Grammar>)>,
) {
    let candidates: Vec<_> = LANGUAGE
        .grammars
        .iter()
        .filter(|g| (g.recognizes)(node, src, imports))
        .collect();
    if !candidates.is_empty() {
        out.push((node, candidates));
        return;
    }
    let mut cursor = node.walk();
    for child in node.named_children(&mut cursor) {
        find_declarations(child, src, imports, out);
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

#[cfg(test)]
mod tests;

/// Index value imports once. A binding identifies the module and original
/// export, even when the local name is aliased.
fn imports<'a>(root: Node, src: &'a str) -> Imports<'a> {
    let text = |node: Node| &src[node.byte_range()];
    let mut bindings = Imports::new();
    let mut cursor = root.walk();
    for stmt in root
        .named_children(&mut cursor)
        .filter(|n| n.kind() == "import_statement")
    {
        if stmt.child(1).is_some_and(|n| n.kind() == "type") {
            continue;
        }
        let Some(module) = stmt.child_by_field_name("source") else {
            continue;
        };
        let module = text(module).trim_matches(['\'', '"']);
        let mut c = stmt.walk();
        let Some(clause) = stmt
            .named_children(&mut c)
            .find(|n| n.kind() == "import_clause")
        else {
            continue;
        };

        let mut c = clause.walk();
        for item in clause.named_children(&mut c) {
            match item.kind() {
                "identifier" => {
                    bindings.insert(text(item), (module, "default"));
                }
                "namespace_import" => {
                    if let Some(id) = item.named_child(0) {
                        bindings.insert(text(id), (module, "*"));
                    }
                }
                "named_imports" => {
                    let mut c = item.walk();
                    for spec in item.named_children(&mut c) {
                        if spec.child(0).is_some_and(|n| n.kind() == "type") {
                            continue;
                        }
                        if let Some(name) = spec.child_by_field_name("name") {
                            let local = spec.child_by_field_name("alias").unwrap_or(name);
                            bindings.insert(text(local), (module, text(name)));
                        }
                    }
                }
                _ => {}
            }
        }
    }
    bindings
}
