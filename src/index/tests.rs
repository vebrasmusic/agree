use super::*;
use crate::block::Mode;
use crate::schema::Kind;

fn block(id: &str, against: Option<&str>) -> Block {
    Block {
        id: id.into(),
        against: against.map(String::from),
        mode: against.map(|_| Mode::Total),
        ..Block::default()
    }
}

fn shape(file: &str, id: &str, name: &str) -> Shape {
    Shape {
        id: id.into(),
        name: name.into(),
        file: file.into(),
        line: 1,
        kind: Kind::Object(vec![]),
    }
}

fn index() -> Index {
    Index::new(
        vec![
            block("address.api", None),
            block("address.ui", Some("address.api")),
            block("billing.ui", None),
            block("user.py", None),
        ],
        vec![
            shape("api.ts", "address.api", "Address"),
            shape("ui.ts", "address.ui", "Address"),
            shape("ui.ts", "billing.ui", "Billing"),
        ],
    )
}

#[test]
fn finds_by_id() {
    let index = index();
    assert_eq!(
        index.block("user.py").map(|b| b.id.as_str()),
        Some("user.py")
    );
    assert!(index.block("nope").is_none());
    assert_eq!(
        index.shape("billing.ui").map(|s| s.name.as_str()),
        Some("Billing")
    );
    // A block whose model wasn't read has no shape.
    assert!(index.shape("user.py").is_none());
}

#[test]
fn finds_by_name_and_file() {
    let index = index();
    let ids: Vec<&str> = index.named("Address").map(|s| s.id.as_str()).collect();
    assert_eq!(ids, ["address.api", "address.ui"]);
    assert_eq!(index.named("Nope").count(), 0);
    let ids: Vec<&str> = index.in_file("ui.ts").map(|s| s.id.as_str()).collect();
    assert_eq!(ids, ["address.ui", "billing.ui"]);
    assert_eq!(index.in_file("nope.ts").count(), 0);
}

#[test]
fn linked_blocks() {
    let index = index();
    assert!(index.linked("address.ui", "address.api"));
    assert!(index.linked("address.api", "address.ui"));
    assert!(index.linked("billing.ui", "billing.ui"));
    assert!(!index.linked("address.api", "billing.ui"));
    assert!(!index.linked("nope", "address.api"));
}
