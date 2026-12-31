use super::*;
use crate::block::{Block, Mode};
use crate::tree::trees;

fn render(blocks: &[Block]) -> String {
    let mut out = Vec::new();
    render_graph(&mut out, &trees(blocks), &Details::new()).unwrap();
    String::from_utf8(out).unwrap()
}

fn root(file: &str, start: usize, id: &str) -> Block {
    Block {
        file: file.into(),
        start,
        id: id.into(),
        ..Block::default()
    }
}

fn child(file: &str, start: usize, id: &str, against: &str, mode: Mode) -> Block {
    Block {
        file: file.into(),
        start,
        id: id.into(),
        against: Some(against.into()),
        mode: Some(mode),
        ..Block::default()
    }
}

#[test]
fn nesting_and_multiple_trees() {
    let out = render(&[
        root("f.py", 1, "a.db"),
        child("f.py", 2, "a.api", "a.db", Mode::Total),
        child("f.py", 3, "a.ui", "a.api", Mode::Partial),
        child("f.py", 4, "a.web", "a.api", Mode::Partial),
        child("f.py", 5, "a.zz", "a.db", Mode::Partial),
        root("g.py", 1, "b.db"),
        root("h.py", 1, "c.db"),
        child("h.py", 2, "c.api", "c.db", Mode::Total),
        root("i.py", 10, "d.db"),
    ]);
    // Columns line up across every tree, so the graph reads as one table.
    // Blocks with nothing checked against them are grouped at the end.
    assert_eq!(
        out,
        "\
a.db                    f.py:1
├── a.api      total    f.py:2
│   ├── a.ui   partial  f.py:3
│   └── a.web  partial  f.py:4
└── a.zz       partial  f.py:5

c.db                    h.py:1
└── c.api      total    h.py:2

b.db                    g.py:1
d.db                    i.py:10
"
    );
}

#[test]
fn omits_empty_mode_column() {
    assert_eq!(render(&[root("f.py", 1, "a.db")]), "a.db  f.py:1\n");
}
