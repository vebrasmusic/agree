use super::*;
use crate::block::Block;

/// Checks shapes read from blocks.
fn run_check(shapes: &[Shape], blocks: &[Block], exact_names: bool) -> Checked {
    check(&Index::new(blocks.to_vec(), shapes.to_vec()), exact_names)
}

fn shape(file: &str, id: &str, fields: Vec<Field>) -> Shape {
    Shape {
        id: id.into(),
        name: id.into(),
        file: file.into(),
        line: 1,
        kind: Kind::Object(fields),
    }
}

/// A field on line.
fn f(name: &str, ty: Type, line: usize) -> Field {
    Field::new(name, ty, line)
}

fn r(id: &str) -> Type {
    Type::Ref(id.into())
}

fn list(ty: Type) -> Type {
    Type::List(Box::new(ty))
}

fn object(fields: Vec<Field>) -> Type {
    Type::Inline(Kind::Object(fields))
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

fn ignoring(mut block: Block, names: &[&str]) -> Block {
    block.ignore = names.iter().map(|n| n.to_string()).collect();
    block
}

/// Checks here against there with mode and returns the problems as text.
fn drift(mode: Mode, here: Vec<Field>, there: Vec<Field>) -> Vec<String> {
    drift_with(child("h", "t", mode), here, there)
}

fn drift_with(block: Block, here: Vec<Field>, there: Vec<Field>) -> Vec<String> {
    let shapes = vec![shape("h.ts", "h", here), shape("t.ts", "t", there)];
    let checked = run_check(&shapes, &[block, root("t")], false);
    assert_eq!(checked.pairs, 1);
    messages(&checked)
}

fn messages(checked: &Checked) -> Vec<String> {
    checked.problems.iter().map(|p| p.to_string()).collect()
}

fn user_fields() -> Vec<Field> {
    vec![
        f("id", Type::String, 2),
        f("name", Type::String, 3),
        f("age", Type::Number, 4),
    ]
}

#[test]
fn identical_fields_agree_in_every_mode() {
    for mode in Mode::ALL {
        assert_eq!(
            drift(mode, user_fields(), user_fields()),
            Vec::<String>::new()
        );
    }
}

#[test]
fn names_match_after_normalizing() {
    let here = vec![f("createdAt", Type::String, 2)];
    let there = vec![f("created_at", Type::String, 5)];
    assert!(drift(Mode::Total, here, there).is_empty());
}

#[test]
fn total_needs_the_same_fields() {
    let here = vec![f("id", Type::String, 2), f("nickname", Type::String, 3)];
    let there = vec![f("id", Type::String, 2), f("email", Type::String, 4)];
    assert_eq!(
        drift(Mode::Total, here, there),
        [
            "h.ts:3: h: nickname: not in t (t.ts:1), and total against t allows only its fields; remove it, or list it in ignore=",
            "h.ts:1: h: email: missing, but total against t needs it (t.ts:4); add it, or list it in ignore=",
        ]
    );
}

#[test]
fn subset_allows_missing_but_not_extra() {
    let here = vec![f("id", Type::String, 2), f("nickname", Type::String, 3)];
    let there = vec![f("id", Type::String, 2), f("email", Type::String, 4)];
    let got = drift(Mode::Subset, here, there);
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(got[0].contains("nickname: not in t"), "{got:?}");
}

#[test]
fn superset_allows_extra_but_not_missing() {
    let here = vec![f("id", Type::String, 2), f("nickname", Type::String, 3)];
    let there = vec![f("id", Type::String, 2), f("email", Type::String, 4)];
    let got = drift(Mode::Superset, here, there);
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(got[0].contains("email: missing"), "{got:?}");
}

#[test]
fn partial_checks_only_shared_fields() {
    let here = vec![f("id", Type::Number, 2), f("nickname", Type::String, 3)];
    let there = vec![f("id", Type::String, 2), f("email", Type::String, 4)];
    assert_eq!(
        drift(Mode::Partial, here, there),
        ["h.ts:2: h: id: number here, but string in t (t.ts:2)"]
    );
}

/// The api leaves password_hash out on purpose, so a new db field it forgot
/// still stands out.
#[test]
fn ignore_lists_fields_left_out_on_purpose() {
    let api = ignoring(child("h", "t", Mode::Superset), &["passwordHash"]);
    let db = vec![
        f("id", Type::String, 2),
        f("password_hash", Type::String, 3),
        f("phone", Type::String, 4),
    ];
    let got = drift_with(api, vec![f("id", Type::String, 2)], db);
    assert_eq!(
        got,
        [
            "h.ts:1: h: phone: missing, but superset against t needs it (t.ts:4); add it, or list it in ignore="
        ]
    );
}

#[test]
fn ignore_works_on_both_sides_and_nested_paths() {
    let block = ignoring(child("h", "t", Mode::Total), &["isExpanded", "address.zip"]);
    let here = vec![
        f("is_expanded", Type::Boolean, 2),
        f("address", object(vec![f("city", Type::String, 4)]), 3),
    ];
    let there = vec![f(
        "address",
        object(vec![f("city", Type::String, 3), f("zip", Type::String, 4)]),
        2,
    )];
    assert_eq!(drift_with(block, here, there), Vec::<String>::new());
}

#[test]
fn type_mismatches() {
    let here = vec![
        f("a", Type::String, 2),
        f("b", list(Type::String), 3),
        f("c", list(Type::Number), 4),
        f("d", object(vec![]), 5),
    ];
    let there = vec![
        f("a", Type::Boolean, 2),
        f("b", Type::String, 3),
        f("c", list(Type::String), 4),
        f("d", Type::Number, 5),
    ];
    assert_eq!(
        drift(Mode::Total, here, there),
        [
            "h.ts:2: h: a: string here, but boolean in t (t.ts:2)",
            "h.ts:3: h: b: list of string here, but string in t (t.ts:3)",
            "h.ts:4: h: c: number here, but string in t (t.ts:4)",
            "h.ts:5: h: d: object here, but number in t (t.ts:5)",
        ]
    );
}

#[test]
fn flags_must_match_unless_skipped() {
    let optional = Field {
        optional: true,
        ..f("a", Type::String, 2)
    };
    let nullable = Field {
        nullable: true,
        ..f("b", Type::String, 3)
    };
    let skipped = Field {
        nullable: true,
        skip_flags: true,
        ..f("c", Type::String, 4)
    };
    let here = vec![optional, nullable, skipped];
    let there = vec![
        f("a", Type::String, 7),
        f("b", Type::String, 8),
        f("c", Type::String, 9),
    ];
    assert_eq!(
        drift(Mode::Total, here, there),
        [
            "h.ts:2: h: a: optional here, but required in t (t.ts:7)",
            "h.ts:3: h: b: nullable here, but not nullable in t (t.ts:8)",
        ]
    );
}

#[test]
fn unknown_types_are_skipped() {
    let here = vec![f("a", Type::Unknown("Money".into()), 2)];
    let there = vec![f("a", Type::Number, 2)];
    assert!(drift(Mode::Total, here, there).is_empty());
}

#[test]
fn inline_objects_compare_their_fields_with_paths() {
    let here = vec![f(
        "address",
        object(vec![
            f("city", Type::String, 3),
            f("geo", object(vec![f("lat", Type::String, 5)]), 4),
        ]),
        2,
    )];
    let there = vec![f(
        "address",
        object(vec![
            f("city", Type::String, 3),
            f(
                "geo",
                object(vec![f("lat", Type::Number, 5), f("lng", Type::Number, 6)]),
                4,
            ),
        ]),
        2,
    )];
    assert_eq!(
        drift(Mode::Total, here, there),
        [
            "h.ts:5: h: address.geo.lat: string here, but number in t (t.ts:5)",
            "h.ts:4: h: address.geo.lng: missing, but total against t needs it (t.ts:6); add it, or list it in ignore=",
        ]
    );
}

#[test]
fn inline_object_against_named_model() {
    // The TypeScript side writes the address inline; the other side names a
    // model in its own block.
    let shapes = vec![
        shape(
            "web/user.ts",
            "user.ui",
            vec![f(
                "address",
                object(vec![f("city", Type::String, 4), f("zip", Type::Number, 5)]),
                3,
            )],
        ),
        shape(
            "api/user.ts",
            "user.api",
            vec![f("address", r("address.api"), 3)],
        ),
        shape(
            "api/address.ts",
            "address.api",
            vec![f("city", Type::String, 2), f("zip", Type::String, 3)],
        ),
    ];
    let blocks = [
        child("user.ui", "user.api", Mode::Total),
        root("user.api"),
        root("address.api"),
    ];
    let checked = run_check(&shapes, &blocks, false);
    assert_eq!(
        messages(&checked),
        [
            "web/user.ts:5: user.ui: address.zip: number here, but string in address.api (api/address.ts:3)"
        ]
    );

    // And the other way round.
    let blocks = [
        root("user.ui"),
        child("user.api", "user.ui", Mode::Total),
        root("address.api"),
    ];
    let checked = run_check(&shapes, &blocks, false);
    assert_eq!(
        messages(&checked),
        [
            "api/address.ts:3: user.api: address.zip: string here, but number in user.ui (web/user.ts:5)"
        ]
    );
}

/// user.ui and user.api both have an address field pointing at a named
/// model; the db/api/ui trees from the design discussion.
fn linked_users(address_ui_against: &str) -> Checked {
    let shapes = vec![
        shape("db.ts", "address.db", vec![]),
        shape("api.ts", "address.api", vec![]),
        shape("ui.ts", "address.ui", vec![]),
        shape(
            "api.ts",
            "user.api",
            vec![
                f("address", r("address.api"), 3),
                f("spouse", r("user.api"), 4),
            ],
        ),
        shape(
            "ui.ts",
            "user.ui",
            vec![
                f("address", r("address.ui"), 3),
                f("spouse", r("user.ui"), 4),
            ],
        ),
    ];
    let blocks = [
        root("address.db"),
        child("address.api", "address.db", Mode::Total),
        child("address.ui", address_ui_against, Mode::Total),
        root("user.api"),
        child("user.ui", "user.api", Mode::Total),
    ];
    run_check(&shapes, &blocks, false)
}

#[test]
fn named_models_must_be_linked_directly() {
    // Case A: address.ui against address.api. The self-references
    // (spouse) are linked through the pair being checked.
    assert!(linked_users("address.api").problems.is_empty());

    // Case B: both against address.db, never against each other.
    assert_eq!(
        messages(&linked_users("address.db")),
        [
            "ui.ts:3: user.ui: address: → address.ui here and → address.api in user.api (api.ts:3), but address.ui isn't checked against address.api; add against=address.api to address.ui"
        ]
    );
}

#[test]
fn pairs_with_an_unreadable_side_are_skipped() {
    let shapes = vec![shape("h.ts", "h", user_fields())];
    let checked = run_check(
        &shapes,
        &[child("h", "t.py", Mode::Total), root("t.py")],
        false,
    );
    assert_eq!((checked.pairs, checked.skipped), (0, 1));
}

#[test]
fn drift_in_a_shared_model_lists_its_users() {
    let shapes = vec![
        shape("api.ts", "address.api", vec![f("zip", Type::String, 2)]),
        shape("ui.ts", "address.ui", vec![f("zip", Type::Number, 2)]),
        shape("ui.ts", "user.ui", vec![f("home", r("address.ui"), 6)]),
        shape(
            "ui.ts",
            "order.ui",
            vec![f("ship_to", list(r("address.ui")), 9)],
        ),
    ];
    let blocks = [
        root("address.api"),
        child("address.ui", "address.api", Mode::Total),
        root("user.ui"),
        root("order.ui"),
    ];
    assert_eq!(
        messages(&run_check(&shapes, &blocks, false)),
        [
            "ui.ts:2: address.ui: zip: number here, but string in address.api (api.ts:2)\n    used by: order.ui.ship_to, user.ui.home"
        ]
    );
}

#[test]
fn exact_names_also_compares_spelling() {
    let shapes = vec![
        shape(
            "h.ts",
            "h",
            vec![f("createdAt", Type::String, 2), f("id", Type::String, 3)],
        ),
        shape(
            "t.py",
            "t",
            vec![f("created_at", Type::String, 5), f("id", Type::String, 6)],
        ),
    ];
    let blocks = [child("h", "t", Mode::Total), root("t")];
    assert!(run_check(&shapes, &blocks, false).problems.is_empty());
    assert_eq!(
        messages(&run_check(&shapes, &blocks, true)),
        [
            r#"h.ts:2: h: createdAt: spelled "createdAt" here, but "created_at" in t (t.py:5), and check.exact_names is on"#
        ]
    );
}
