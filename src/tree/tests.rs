use super::*;
use crate::block::Mode;

/// Renders trees as "id(child,child)" for compact comparisons.
fn shape(nodes: &[Node]) -> String {
    nodes
        .iter()
        .map(|n| {
            if n.children.is_empty() {
                n.block.id.clone()
            } else {
                format!("{}({})", n.block.id, shape(&n.children))
            }
        })
        .collect::<Vec<_>>()
        .join(",")
}

fn root(id: &str) -> Block {
    Block {
        id: id.into(),
        ..Block::default()
    }
}

fn child(id: &str, against: &str, mode: Mode) -> Block {
    Block {
        id: id.into(),
        against: Some(against.into()),
        mode: Some(mode),
        ..Block::default()
    }
}

#[test]
fn nests_children_under_parents() {
    let trees = trees(&[
        child("banana.ui", "banana.api", Mode::Partial),
        root("banana.db"),
        child("banana.api", "banana.db", Mode::Total),
        child("banana.admin", "banana.db", Mode::Partial),
        root("apple.db"),
    ]);
    // Roots and siblings are sorted by id so output is stable, except that
    // roots with nothing checked against them come last.
    assert_eq!(
        shape(&trees),
        "banana.db(banana.admin,banana.api(banana.ui)),apple.db"
    );
}

#[test]
fn keeps_block_data() {
    let b = Block {
        file: "a.py".into(),
        start: 3,
        end: 9,
        id: "a".into(),
        body: "x\n".into(),
        ..Block::default()
    };
    let trees = trees(std::slice::from_ref(&b));
    assert_eq!(
        trees,
        vec![Node {
            block: b,
            children: vec![]
        }]
    );
}

#[test]
fn empty() {
    assert!(trees(&[]).is_empty());
}
