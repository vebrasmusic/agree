//! Parse a TypeScript file once, then dispatch its marked declarations.
mod native;

use super::{Grammar, Language, Parsed, Reader, select};
use crate::block::Block;
use crate::schema::Type;
use tree_sitter::{Node, Parser};

pub const LANGUAGE: Language = Language {
    grammars: &[native::GRAMMAR],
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
    find_declarations(tree.root_node(), src, &mut declarations);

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
                        "block {:?} has no interface or type alias to check",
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
    out: &mut Vec<(Node<'t>, Vec<&'static Grammar>)>,
) {
    let candidates: Vec<_> = LANGUAGE
        .grammars
        .iter()
        .filter(|g| (g.recognizes)(node, src))
        .collect();
    if !candidates.is_empty() {
        out.push((node, candidates));
        return;
    }
    let mut cursor = node.walk();
    for child in node.named_children(&mut cursor) {
        find_declarations(child, src, out);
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
