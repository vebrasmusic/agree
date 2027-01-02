use super::*;
use crate::block::{self, Problem};
use crate::schema::{Field, Kind, Shape};

/// Finds the blocks in src, as agree run would, and parses them.
fn parse_ts(file: &str, src: &str) -> Parsed {
    let src = src.strip_prefix('\n').unwrap_or(src);
    let (blocks, problems) = block::parse(file, src);
    assert!(
        problems.is_empty(),
        "bad markers in test source: {problems:?}"
    );
    let blocks: Vec<&Block> = blocks.iter().collect();
    parse(file, src, &blocks)
}

/// Parses src, which must hold one block with one readable model, and
/// returns its fields.
#[track_caller]
fn fields_of(src: &str) -> Vec<Field> {
    let parsed = parse_ts("a.ts", src);
    assert!(
        parsed.problems.is_empty() && parsed.warnings.is_empty(),
        "problems: {:?}\nwarnings: {:?}",
        parsed.problems,
        parsed.warnings
    );
    assert_eq!(parsed.shapes.len(), 1, "{:?}", parsed.shapes);
    let Kind::Object(fields) = parsed.shapes.into_iter().next().unwrap().kind;
    fields
}

/// The type of each field in an interface with the given body.
#[track_caller]
fn types_of(body: &str) -> Vec<(String, Type)> {
    let src = format!("// agree: id=a\ninterface A {{\n{body}\n}}\n// agree: end\n");
    fields_of(&src)
        .into_iter()
        .map(|f| (f.name, f.ty))
        .collect()
}

fn r(name: &str) -> Type {
    Type::Ref(name.into())
}

fn list(ty: Type) -> Type {
    Type::List(Box::new(ty))
}

fn unknown(text: &str) -> Type {
    Type::Unknown(text.into())
}

#[test]
fn parses_nested_interface() {
    let parsed = parse_ts(
        "web/user.ts",
        "
import { BillingAddress } from './billing';

// agree: id=user.ui against=user.api mode=total
export interface User {
  name: string;
  tags: string[];
  spouse: User | null;
  billing?: BillingAddress;
  address: {
    city: string;
    geo: { lat: number; lng: number };
  };
}
// agree: end
",
    );
    assert!(parsed.problems.is_empty(), "{:?}", parsed.problems);
    assert!(parsed.warnings.is_empty(), "{:?}", parsed.warnings);

    let geo = Type::Inline(Kind::Object(vec![
        Field::new("lat", r("number"), 11),
        Field::new("lng", r("number"), 11),
    ]));
    let address = Type::Inline(Kind::Object(vec![
        Field::new("city", r("string"), 10),
        Field::new("geo", geo, 11),
    ]));
    let want = Shape {
        id: "user.ui".into(),
        name: "User".into(),
        file: "web/user.ts".into(),
        line: 4,
        kind: Kind::Object(vec![
            Field::new("name", r("string"), 5),
            Field::new("tags", list(r("string")), 6),
            Field {
                nullable: true,
                ..Field::new("spouse", r("User"), 7)
            },
            Field {
                optional: true,
                ..Field::new("billing", r("BillingAddress"), 8)
            },
            Field::new("address", address, 9),
        ]),
    };
    assert_eq!(parsed.shapes, vec![want]);
}

#[test]
fn parses_object_type_alias() {
    let parsed = parse_ts(
        "point.ts",
        "// agree: id=point
type Point = {
    x: number;
    labels?: string[] | null;
};
// agree: end
",
    );
    assert!(
        parsed.problems.is_empty() && parsed.warnings.is_empty(),
        "{parsed:?}"
    );
    assert_eq!(
        parsed.shapes,
        vec![Shape {
            id: "point".into(),
            name: "Point".into(),
            file: "point.ts".into(),
            line: 2,
            kind: Kind::Object(vec![
                Field::new("x", r("number"), 3),
                Field {
                    optional: true,
                    nullable: true,
                    ..Field::new("labels", list(r("string")), 4)
                },
            ]),
        }]
    );
}

#[test]
fn parses_tsx() {
    let parsed = parse_ts(
        "Card.tsx",
        "
// agree: id=card.props
interface CardProps { title: string }
// agree: end
export const Card = (p: CardProps) => <div>{p.title}</div>;
",
    );
    assert!(parsed.problems.is_empty(), "{:?}", parsed.problems);
    assert!(parsed.warnings.is_empty(), "{parsed:?}");
    assert_eq!(
        parsed.shapes,
        vec![Shape {
            id: "card.props".into(),
            name: "CardProps".into(),
            file: "Card.tsx".into(),
            line: 2,
            kind: Kind::Object(vec![Field::new("title", r("string"), 2)]),
        }]
    );
}

#[test]
fn optional_and_nullable() {
    let src = "
// agree: id=a
interface A {
  plain: string;
  question?: string;
  nullable: string | null;
  undef: string | undefined;
  both?: string | null | undefined;
  parens: (string | null);
  nullFirst: null | string;
}
// agree: end
";
    let flags: Vec<_> = fields_of(src)
        .into_iter()
        .map(|f| (f.name, f.optional, f.nullable, f.ty))
        .collect();
    let s = r("string");
    assert_eq!(
        flags,
        [
            ("plain".into(), false, false, s.clone()),
            ("question".into(), true, false, s.clone()),
            ("nullable".into(), false, true, s.clone()),
            ("undef".into(), true, false, s.clone()),
            ("both".into(), true, true, s.clone()),
            ("parens".into(), false, true, s.clone()),
            ("nullFirst".into(), false, true, s.clone()),
        ]
    );
}

#[test]
fn lists() {
    assert_eq!(
        types_of(
            "
a: string[];
b: Array<number>;
c: ReadonlyArray<Tag>;
d: readonly string[];
e: { id: string }[];
f: string[][];
g: (string | null)[];
"
        ),
        [
            ("a".into(), list(r("string"))),
            ("b".into(), list(r("number"))),
            ("c".into(), list(r("Tag"))),
            ("d".into(), list(r("string"))),
            (
                "e".into(),
                list(Type::Inline(Kind::Object(vec![Field::new(
                    "id",
                    r("string"),
                    8
                )])))
            ),
            ("f".into(), list(list(r("string")))),
            ("g".into(), list(unknown("(string | null)"))),
        ]
    );
}

/// Named types are left for resolution to decide; anything else agree can't
/// represent yet is kept as written.
#[test]
fn names_and_unknowns() {
    assert_eq!(
        types_of(
            "
a: Date;
b: any;
c: Foo.Bar;
d: Record<string, Tag>;
e: \"red\" | \"blue\";
f: A & B;
g: string | number;
h: [string, number];
"
        ),
        [
            ("a".into(), r("Date")),
            ("b".into(), r("any")),
            ("c".into(), r("Foo.Bar")),
            ("d".into(), unknown("Record<string, Tag>")),
            ("e".into(), unknown("\"red\" | \"blue\"")),
            ("f".into(), unknown("A & B")),
            ("g".into(), unknown("string | number")),
            ("h".into(), unknown("[string, number]")),
        ]
    );
}

#[test]
fn quoted_property_names() {
    let fields = fields_of(
        "
// agree: id=a
interface A { \"created-at\": string; 'x-id': string }
// agree: end
",
    );
    let names: Vec<_> = fields
        .iter()
        .map(|f| (f.name.as_str(), f.key.as_str()))
        .collect();
    assert_eq!(names, [("created-at", "created_at"), ("x-id", "x_id")]);
}

#[test]
fn comments_are_ignored() {
    let fields = fields_of(
        "
// agree: id=a
interface A {
  // The user's name.
  name: string; /* trailing */
}
// agree: end
",
    );
    assert_eq!(fields.len(), 1);
}

/// The problem and warning messages from parsing src, as "line: msg".
fn messages(src: &str) -> (Vec<String>, Vec<String>) {
    let parsed = parse_ts("a.ts", src);
    let show = |ps: &[Problem]| -> Vec<String> {
        ps.iter()
            .map(|p| format!("{}: {}", p.line, p.msg))
            .collect()
    };
    (show(&parsed.problems), show(&parsed.warnings))
}

#[test]
fn block_problems() {
    let cases = [
        (
            "// agree: id=a\nconst x = 1;\n// agree: end\n",
            r#"1: block "a" has no supported model declaration to check"#,
        ),
        (
            "// agree: id=a\ninterface A { x: string }\ninterface B { y: string }\n// agree: end\n",
            r#"1: block "a" declares 2 models (A, B); put each in its own agree block"#,
        ),
        (
            "// agree: id=a\ntype A = string | number;\n// agree: end\n",
            "2: type A = string | number isn't an object type; agree can only check object types",
        ),
        (
            "// agree: id=a\ninterface A { x: string; y: }\n// agree: end\n",
            "2: A has a syntax error, so agree can't read it",
        ),
    ];
    for (src, want) in cases {
        let (problems, warnings) = messages(src);
        assert_eq!(problems, [want], "{src:?}");
        assert!(warnings.is_empty(), "{src:?}: {warnings:?}");
    }
}

#[test]
fn a_declaration_outside_the_block_is_not_its_model() {
    let (problems, _) = messages(
        "
interface Before { x: string }
// agree: id=a
// agree: end
interface After { x: string }
",
    );
    assert_eq!(
        problems,
        [r#"2: block "a" has no supported model declaration to check"#]
    );
}

#[test]
fn skipped_parts_are_warnings() {
    let (problems, warnings) = messages(
        "
// agree: id=a
interface A<T> extends Base {
  name: string;
  greet(): void;
  [key: string]: unknown;
}
// agree: end
",
    );
    assert!(problems.is_empty(), "{problems:?}");
    assert_eq!(
        warnings,
        [
            "2: A<T> is generic; agree doesn't check type parameters yet",
            "2: A extends Base; agree doesn't check inherited fields yet",
            r#"4: agree can't check "greet(): void" yet, so it's skipped"#,
            r#"5: agree can't check "[key: string]: unknown" yet, so it's skipped"#,
        ]
    );
}

#[test]
fn blocks_in_one_file_get_their_own_models() {
    let parsed = parse_ts(
        "a.ts",
        "
// agree: id=address.ui
interface Address { city: string }
// agree: end

// agree: id=user.ui
interface User { address: Address }
// agree: end
",
    );
    assert!(parsed.problems.is_empty(), "{:?}", parsed.problems);
    let ids: Vec<_> = parsed
        .shapes
        .iter()
        .map(|s| (s.id.as_str(), s.name.as_str(), s.line))
        .collect();
    assert_eq!(ids, [("address.ui", "Address", 2), ("user.ui", "User", 6)]);
}

#[test]
fn declarations_between_blocks_belong_to_none() {
    let parsed = parse_ts(
        "a.ts",
        "
interface Before { x: string }
// agree: id=a
interface A { x: string }
// agree: end
interface Between { x: string }
// agree: id=empty
// agree: end
type Gap = { y: number };
// agree: id=b
type B = { y: number };
// agree: end
interface After { x: string }
",
    );
    let ids: Vec<_> = parsed
        .shapes
        .iter()
        .map(|s| (s.id.as_str(), s.name.as_str()))
        .collect();
    assert_eq!(ids, [("a", "A"), ("b", "B")]);
    let problems: Vec<_> = parsed.problems.iter().map(|p| p.to_string()).collect();
    assert_eq!(
        problems,
        [r#"a.ts:6: block "empty" has no supported model declaration to check"#]
    );
}

#[test]
fn zod_exact_shape() {
    let parsed = parse_ts(
        "a.ts",
        r#"import z from "zod";
// agree: id=order
export const Order = z.object({
  "order-id": z.uuid(),
  placedAt: z.iso.datetime().nullable(),
  items: Item.array().optional(),
  shipping: z.optional(z.object({ zip: z.string().min(1) })),
});
// agree: end"#,
    );
    assert!(
        parsed.problems.is_empty() && parsed.warnings.is_empty(),
        "{parsed:?}"
    );
    assert_eq!(
        parsed.shapes,
        [Shape {
            id: "order".into(),
            file: "a.ts".into(),
            name: "Order".into(),
            line: 3,
            kind: Kind::Object(vec![
                Field::new("order-id", r("string"), 4),
                Field {
                    nullable: true,
                    ..Field::new("placedAt", r("string"), 5)
                },
                Field {
                    optional: true,
                    ..Field::new("items", list(r("Item")), 6)
                },
                Field {
                    optional: true,
                    ..Field::new(
                        "shipping",
                        Type::Inline(Kind::Object(vec![Field::new("zip", r("string"), 7)])),
                        7
                    )
                },
            ])
        }]
    );
}

#[test]
fn zod_rejects_lookalikes_and_incomplete_models() {
    for src in [
        "import type {z} from 'zod';\n// agree: id=a\nconst A=z.object({});\n// agree: end",
        "import {type z} from 'zod';\n// agree: id=a\nconst A=z.object({});\n// agree: end",
        "import {z} from 'zod';\nfunction f(z: any) {\n// agree: id=a\nconst A=z.object({});\n// agree: end\n}",
        "import {z} from 'zod';\n// agree: id=a\nconst A=z.object({}).extend({id:z.int()});\n// agree: end",
        "import {z} from 'zod';\n// agree: id=a\nconst A=z.object({id: });\n// agree: end",
        "import {z} from 'zod';\n// agree: id=a grammar=native\nconst A=z.object({});\n// agree: end",
    ] {
        let p = parse_ts("a.ts", src);
        assert!(
            p.shapes.is_empty() && !p.problems.is_empty(),
            "{src}: {p:?}"
        );
    }
}
