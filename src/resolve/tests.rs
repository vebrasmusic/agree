use super::*;
use crate::block::Block;
use crate::schema::Shape;

fn shape(file: &str, id: &str, name: &str, line: usize, fields: Vec<Field>) -> Shape {
    Shape {
        id: id.into(),
        name: name.into(),
        file: file.into(),
        line,
        kind: Kind::Object(fields),
    }
}

/// Resolves shapes as if each came from its own block.
fn resolve_shapes(shapes: Vec<Shape>, overrides: &BTreeMap<String, Override>) -> Out {
    resolve_with_blocks(shapes, &[], overrides)
}

/// Resolves shapes as if each came from its own block, alongside blocks
/// with the extra ids whose models couldn't be read.
fn resolve_with_blocks(
    shapes: Vec<Shape>,
    unreadable: &[&str],
    overrides: &BTreeMap<String, Override>,
) -> Out {
    let mut blocks: Vec<Block> = shapes
        .iter()
        .map(|s| Block {
            file: s.file.clone(),
            start: s.line.saturating_sub(1),
            id: s.id.clone(),
            ..Block::default()
        })
        .collect();
    for id in unreadable {
        blocks.push(Block {
            file: "x.py".into(),
            start: 1,
            id: id.to_string(),
            ..Block::default()
        });
    }
    let mut index = Index::new(blocks, shapes);
    let resolved = resolve(&mut index, overrides);
    Out {
        shapes: index.shapes,
        problems: resolved.problems,
        warnings: resolved.warnings,
        unknown: resolved.unknown,
    }
}

/// The resolved shapes, and what resolve reported.
struct Out {
    shapes: Vec<Shape>,
    problems: Vec<Problem>,
    warnings: Vec<Problem>,
    unknown: BTreeSet<String>,
}

/// A field with a ref= comment.
fn with_ref(field: Field, id: &str) -> Field {
    Field {
        ref_to: Some(id.into()),
        ..field
    }
}

fn r(name: &str) -> Type {
    Type::Ref(name.into())
}

fn list(ty: Type) -> Type {
    Type::List(Box::new(ty))
}

fn overrides(entries: &[(&str, Option<Type>, usize)]) -> BTreeMap<String, Override> {
    entries
        .iter()
        .map(|(name, ty, line)| {
            (
                name.to_string(),
                Override {
                    ty: ty.clone(),
                    line: *line,
                },
            )
        })
        .collect()
}

/// The resolved type of each field of the first shape.
fn field_types(resolved: &Out) -> Vec<(String, Type)> {
    let Kind::Object(fields) = &resolved.shapes[0].kind;
    fields
        .iter()
        .map(|f| (f.name.clone(), f.ty.clone()))
        .collect()
}

fn messages(resolved: &Out) -> Vec<String> {
    resolved.warnings.iter().map(|p| p.to_string()).collect()
}

#[test]
fn primitives_and_blocks() {
    let resolved = resolve_shapes(
        vec![
            shape(
                "web/user.ts",
                "user.ui",
                "User",
                2,
                vec![
                    Field::new("name", r("string"), 3),
                    Field::new("born", r("Date"), 4),
                    Field::new("age", r("number"), 5),
                    Field::new("admin", r("boolean"), 6),
                    Field::new("spouse", r("User"), 7),
                    Field::new("homes", list(r("Address")), 8),
                ],
            ),
            shape("web/address.ts", "address.ui", "Address", 2, vec![]),
        ],
        &BTreeMap::new(),
    );
    assert!(resolved.warnings.is_empty(), "{:?}", resolved.warnings);
    assert!(resolved.unknown.is_empty());
    assert_eq!(
        field_types(&resolved),
        [
            ("name".into(), Type::String),
            ("born".into(), Type::String),
            ("age".into(), Type::Number),
            ("admin".into(), Type::Boolean),
            ("spouse".into(), r("user.ui")),
            ("homes".into(), list(r("address.ui"))),
        ]
    );
}

#[test]
fn inline_objects_are_resolved_too() {
    let resolved = resolve_shapes(
        vec![shape(
            "a.ts",
            "a",
            "A",
            1,
            vec![Field::new(
                "address",
                Type::Inline(Kind::Object(vec![
                    Field::new("city", r("string"), 3),
                    Field::new("zip", r("Zip"), 4),
                ])),
                2,
            )],
        )],
        &BTreeMap::new(),
    );
    assert_eq!(
        field_types(&resolved),
        [(
            "address".into(),
            Type::Inline(Kind::Object(vec![
                Field::new("city", Type::String, 3),
                Field::new("zip", Type::Unknown("Zip".into()), 4),
            ]))
        )]
    );
    // The path names the nested field.
    assert_eq!(
        messages(&resolved),
        [
            r#"a.ts:4: a: address.zip: unknown type "Zip"; declare it in an agree block or set it in [overrides]"#
        ]
    );
}

#[test]
fn unknown_types_are_collected() {
    let resolved = resolve_shapes(
        vec![shape(
            "a.ts",
            "a",
            "A",
            1,
            vec![
                Field::new("x", r("NonEmptySlice"), 2),
                Field::new("y", r("NonEmptySlice"), 3),
                Field::new("z", Type::Unknown("Record<string, X>".into()), 4),
            ],
        )],
        &BTreeMap::new(),
    );
    assert_eq!(
        resolved.unknown.iter().collect::<Vec<_>>(),
        ["NonEmptySlice", "Record<string, X>"]
    );
    assert_eq!(resolved.warnings.len(), 3, "one per field");
}

#[test]
fn overrides_set_types() {
    let resolved = resolve_shapes(
        vec![shape(
            "a.ts",
            "a",
            "A",
            1,
            vec![
                Field::new("price", r("Decimal"), 2),
                Field::new("meta", Type::Unknown("Record<string, X>".into()), 3),
                Field::new("tag", r("Tag"), 4),
            ],
        )],
        &overrides(&[
            ("Decimal", Some(Type::Number), 10),
            ("Record<string, X>", Some(Type::String), 11),
            ("Tag", None, 12),
        ]),
    );
    assert_eq!(
        field_types(&resolved),
        [
            ("price".into(), Type::Number),
            ("meta".into(), Type::String),
            ("tag".into(), Type::Unknown("Tag".into())),
        ]
    );
    // An override that isn't filled in is reported once, in agree.toml, and
    // not again at each field that uses it.
    assert_eq!(
        messages(&resolved),
        [
            r#"agree.toml:12: override "Tag" hasn't been filled in; set it to "string", "number" or "boolean""#
        ]
    );
    assert!(resolved.unknown.is_empty());
}

#[test]
fn primitives_win_over_overrides() {
    let resolved = resolve_shapes(
        vec![shape(
            "a.ts",
            "a",
            "A",
            1,
            vec![Field::new("x", r("string"), 2)],
        )],
        &overrides(&[("string", Some(Type::Number), 5)]),
    );
    assert_eq!(field_types(&resolved), [("x".into(), Type::String)]);
}

#[test]
fn same_name_prefers_same_file() {
    let resolved = resolve_shapes(
        vec![
            shape(
                "web/user.ts",
                "user.ui",
                "User",
                5,
                vec![Field::new("address", r("Address"), 6)],
            ),
            shape("web/user.ts", "user.address.ui", "Address", 1, vec![]),
            shape("web/billing.ts", "billing.address.ui", "Address", 1, vec![]),
        ],
        &BTreeMap::new(),
    );
    assert!(resolved.warnings.is_empty(), "{:?}", resolved.warnings);
    assert_eq!(
        field_types(&resolved),
        [("address".into(), r("user.address.ui"))]
    );
}

#[test]
fn same_name_in_other_files_is_ambiguous() {
    let resolved = resolve_shapes(
        vec![
            shape(
                "web/user.ts",
                "user.ui",
                "User",
                1,
                vec![Field::new("address", r("Address"), 2)],
            ),
            shape("web/billing.ts", "billing.address.ui", "Address", 3, vec![]),
            shape(
                "web/shipping.ts",
                "shipping.address.ui",
                "Address",
                1,
                vec![],
            ),
        ],
        &BTreeMap::new(),
    );
    assert_eq!(
        field_types(&resolved),
        [("address".into(), Type::Unknown("Address".into()))]
    );
    assert_eq!(
        messages(&resolved),
        [
            r#"web/user.ts:2: user.ui: address: "Address" matches 2 agree blocks: billing.address.ui (web/billing.ts:3), shipping.address.ui (web/shipping.ts:1); add // agree: ref=<id> to the field to pick one"#
        ]
    );
    // Ambiguous isn't unknown, so it isn't added to [overrides].
    assert!(resolved.unknown.is_empty());
}

/// Two Address blocks in other files, and a User with user_fields.
fn colliding_addresses(user_fields: Vec<Field>) -> Vec<Shape> {
    vec![
        shape("web/user.ts", "user.ui", "User", 2, user_fields),
        shape("web/billing.ts", "billing.address.ui", "Address", 2, vec![]),
        shape(
            "web/shipping.ts",
            "shipping.address.ui",
            "Address",
            2,
            vec![],
        ),
    ]
}

#[test]
fn field_refs_pick_between_same_names() {
    let resolved = resolve_shapes(
        colliding_addresses(vec![
            with_ref(
                Field::new("shipping", r("Address"), 3),
                "shipping.address.ui",
            ),
            with_ref(Field::new("billing", r("Address"), 4), "billing.address.ui"),
            with_ref(
                Field::new("past", list(r("Address")), 5),
                "shipping.address.ui",
            ),
        ]),
        &BTreeMap::new(),
    );
    assert!(resolved.problems.is_empty(), "{:?}", resolved.problems);
    assert!(resolved.warnings.is_empty(), "{:?}", resolved.warnings);
    assert_eq!(
        field_types(&resolved),
        [
            ("shipping".into(), r("shipping.address.ui")),
            ("billing".into(), r("billing.address.ui")),
            ("past".into(), list(r("shipping.address.ui"))),
        ]
    );
}

#[test]
fn field_ref_wins_over_everything() {
    // Even a primitive name, an override, or a model in the same file.
    let resolved = resolve_shapes(
        vec![
            shape(
                "a.ts",
                "a",
                "A",
                2,
                vec![with_ref(Field::new("d", r("Date"), 3), "my.date")],
            ),
            shape("a.ts", "local.date", "Date", 6, vec![]),
            shape("b.ts", "my.date", "MyDate", 2, vec![]),
        ],
        &overrides(&[("Date", Some(Type::Number), 1)]),
    );
    assert_eq!(field_types(&resolved), [("d".into(), r("my.date"))]);
}

#[test]
fn field_ref_does_not_reach_into_inline_objects() {
    let resolved = resolve_shapes(
        vec![
            shape(
                "a.ts",
                "a",
                "A",
                1,
                vec![with_ref(
                    Field::new(
                        "wrapper",
                        Type::Inline(Kind::Object(vec![Field::new("inner", r("Address"), 3)])),
                        2,
                    ),
                    "address.ui",
                )],
            ),
            shape("b.ts", "address.ui", "Address", 1, vec![]),
        ],
        &BTreeMap::new(),
    );
    // The inner field still resolves by name; the ref= was misplaced.
    assert_eq!(
        field_types(&resolved),
        [(
            "wrapper".into(),
            Type::Inline(Kind::Object(vec![Field::new("inner", r("address.ui"), 3)]))
        )]
    );
    assert_eq!(
        problem_messages(&resolved),
        [
            "a.ts:2: a: wrapper: ref= needs a field whose type names a model, such as Address or Address[]"
        ]
    );
}

fn problem_messages(resolved: &Out) -> Vec<String> {
    resolved.problems.iter().map(|p| p.to_string()).collect()
}

#[test]
fn field_ref_on_a_primitive_field() {
    let resolved = resolve_shapes(
        vec![shape(
            "a.ts",
            "a",
            "A",
            1,
            vec![with_ref(
                Field::new("x", Type::Unknown("Record<string, X>".into()), 2),
                "b",
            )],
        )],
        &BTreeMap::new(),
    );
    assert_eq!(
        problem_messages(&resolved)[0],
        "a.ts:2: a: x: ref= needs a field whose type names a model, such as Address or Address[]"
    );
}

#[test]
fn field_ref_to_a_missing_or_unreadable_block() {
    let resolved = resolve_with_blocks(
        vec![shape(
            "web/user.ts",
            "user.ui",
            "User",
            2,
            vec![
                with_ref(Field::new("address", r("Address"), 3), "address.py"),
                with_ref(Field::new("other", r("Other"), 4), "nope"),
            ],
        )],
        &["address.py"],
        &BTreeMap::new(),
    );
    assert_eq!(
        field_types(&resolved),
        [
            ("address".into(), Type::Unknown("address.py".into())),
            ("other".into(), Type::Unknown("nope".into())),
        ]
    );
    assert_eq!(
        problem_messages(&resolved),
        [
            r#"web/user.ts:3: user.ui: address: ref=address.py, but block "address.py" has no model agree could read"#,
            r#"web/user.ts:4: user.ui: other: ref=nope, but block "nope" doesn't exist"#,
        ]
    );
    // A broken ref= is a problem, not an unknown type for [overrides].
    assert!(resolved.unknown.is_empty());
}
