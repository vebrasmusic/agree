use super::*;

#[test]
fn grammar_by_extension() {
    let cases = [
        ("web/user.ts", Some("TypeScript")),
        ("web/User.tsx", Some("TypeScript")),
        ("user.d.ts", Some("TypeScript")),
        ("backend/schemas.py", None),
        ("README.md", None),
        ("Makefile", None),
        ("web.ts/readme", None),
    ];
    for (file, want) in cases {
        assert_eq!(
            grammar_for(file).map(|g| g.name),
            want,
            "grammar_for({file:?})"
        );
    }
}

#[test]
fn grammars_have_distinct_extensions() {
    let mut seen = std::collections::HashSet::new();
    for g in GRAMMARS {
        for ext in g.extensions {
            assert!(seen.insert(ext), "{ext:?} is claimed by two grammars");
        }
    }
}

/// Parses src as TypeScript and reads its field notes.
fn notes(src: &str) -> (Vec<Shape>, Vec<String>) {
    let src = src.strip_prefix('\n').unwrap_or(src);
    let (blocks, problems) = crate::block::parse("a.ts", src);
    assert!(problems.is_empty(), "{problems:?}");
    let blocks: Vec<&Block> = blocks.iter().collect();
    let mut parsed = (typescript::GRAMMAR.parse)("a.ts", src, &blocks);
    assert!(parsed.problems.is_empty(), "{:?}", parsed.problems);
    let problems = read_field_notes("a.ts", src, &mut parsed.shapes);
    let messages = problems.iter().map(|p| p.to_string()).collect();
    (parsed.shapes, messages)
}

/// Each field's (name, ref_to, skip_flags), depth first.
fn field_notes(shapes: &[Shape]) -> Vec<(String, Option<String>, bool)> {
    fn walk(fields: &[Field], out: &mut Vec<(String, Option<String>, bool)>) {
        for f in fields {
            out.push((f.name.clone(), f.ref_to.clone(), f.skip_flags));
            if let Some(inner) = inline_fields(&f.ty) {
                walk(inner, out);
            }
        }
    }
    let mut out = Vec::new();
    for s in shapes {
        let Kind::Object(fields) = &s.kind;
        walk(fields, &mut out);
    }
    out
}

#[test]
fn reads_field_notes() {
    let (shapes, problems) = notes(
        "
// agree: id=user.ui
interface User {
  name: string;
  shipping: Address; // agree: ref=shipping.address.ui
  email: string | null; // agree: skip=flags
  past: Address[]; /* agree: ref=shipping.address.ui skip=flags */
  settings: {
    theme: Theme; // agree: ref=theme.ui
  };
  note: string; // see the agree: section of the docs
}
// agree: end
",
    );
    assert!(problems.is_empty(), "{problems:?}");
    let shipping = Some("shipping.address.ui".to_string());
    assert_eq!(
        field_notes(&shapes),
        [
            ("name".into(), None, false),
            ("shipping".into(), shipping.clone(), false),
            ("email".into(), None, true),
            ("past".into(), shipping, true),
            ("settings".into(), None, false),
            ("theme".into(), Some("theme.ui".into()), false),
            ("note".into(), None, false),
        ]
    );
}

#[test]
fn field_note_problems() {
    let cases = [
        (
            "x: A; // agree: ref=",
            r#"a.ts:3: malformed field note "ref="; expected ref=<block id> or skip=flags"#,
        ),
        (
            "x: A; // agree: ref",
            r#"a.ts:3: malformed field note "ref"; expected ref=<block id> or skip=flags"#,
        ),
        (
            "x: A; // agree: ref=.bad",
            r#"a.ts:3: invalid ref ".bad"; it must be a block id"#,
        ),
        (
            "x: A; // agree: ref=a ref=b",
            r#"a.ts:3: duplicate key "ref""#,
        ),
        (
            "x: A; // agree: skip=type",
            r#"a.ts:3: unknown skip "type"; expected skip=flags"#,
        ),
        (
            "x: A; // agree: id=x",
            r#"a.ts:3: unknown key "id" for a field; expected ref or skip"#,
        ),
        (
            "x: { a: A; b: B }; // agree: ref=a",
            "a.ts:3: this agree: comment is on a line with several fields; put the field it's for on its own line",
        ),
    ];
    for (field, want) in cases {
        let src = format!("\n// agree: id=a\ninterface A {{\n{field}\n}}\n// agree: end\n");
        let (_, problems) = notes(&src);
        assert_eq!(problems, [want], "{field:?}");
    }
}
