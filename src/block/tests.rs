use super::*;

fn parse_src(src: &str) -> (Vec<Block>, Vec<Problem>) {
    parse("f.txt", src.strip_prefix('\n').unwrap_or(src))
}

/// Fails unless problems holds exactly one entry, in f.txt on line, whose
/// message contains substr.
#[track_caller]
fn want_problem(problems: &[Problem], line: usize, substr: &str) {
    assert_eq!(problems.len(), 1, "want 1 problem, got {problems:?}");
    let p = &problems[0];
    assert!(
        p.file == "f.txt" && p.line == line && p.msg.contains(substr),
        "problem = {p}, want f.txt:{line} containing {substr:?}"
    );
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
fn parse_root_block() {
    let (blocks, problems) = parse_src(
        "
# agree: id=banana.db
class Banana(Base):
    name = Column(String)
# agree: end
",
    );
    assert!(problems.is_empty(), "{problems:?}");
    let want = Block {
        file: "f.txt".into(),
        start: 1,
        end: 4,
        id: "banana.db".into(),
        body: "class Banana(Base):\n    name = Column(String)\n".into(),
        ..Block::default()
    };
    assert_eq!(blocks, vec![want]);
}

#[test]
fn parse_derived_block_in_any_key_order() {
    let (blocks, problems) = parse_src(
        "
const x = 1
  // agree: mode=partial against=banana.db id=banana.api
  export const Banana = z.object({})
  // agree: end
",
    );
    assert!(problems.is_empty(), "{problems:?}");
    assert_eq!(blocks.len(), 1);
    let b = &blocks[0];
    assert_eq!(
        (b.id.as_str(), b.against.as_deref(), b.mode, b.start, b.end),
        ("banana.api", Some("banana.db"), Some(Mode::Partial), 2, 4)
    );
}

#[test]
fn parse_comment_styles() {
    for src in [
        "# agree: id=a\n# agree: end\n",
        "# agree:id=a\n# agree:end\n",
        "// agree: id=a\n// agree: end\n",
        "-- agree: id=a\n-- agree: end\n",
        "/* agree: id=a */\n/* agree: end */\n",
        "<!-- agree: id=a -->\n<!-- agree: end -->\n",
    ] {
        let (blocks, problems) = parse("f.txt", src);
        assert!(
            problems.is_empty() && blocks.len() == 1 && blocks[0].id == "a",
            "{src:?}: blocks={blocks:?} problems={problems:?}"
        );
    }
}

#[test]
fn parse_ignores_non_markers() {
    let (blocks, problems) = parse_src(
        r#"
# I agree with this approach
# we all agree: ship it
x = "agree: id=a"
# agreement id=a
# agree with this approach
# agree
// agree endpoints use id=a
"#,
    );
    assert!(
        blocks.is_empty() && problems.is_empty(),
        "{blocks:?} {problems:?}"
    );
}

/// Anything after "agree:" is a marker, so prose there is reported rather
/// than silently ignored.
#[test]
fn parse_reports_prose_after_colon() {
    let (blocks, problems) = parse_src("# agree: looks right\n# agree: end\n");
    assert!(blocks.is_empty(), "{blocks:?}");
    let msgs: Vec<_> = problems.iter().map(|p| p.msg.as_str()).collect();
    assert_eq!(
        msgs,
        [
            r#"malformed argument "looks"; expected key=value"#,
            r#"malformed argument "right"; expected key=value"#,
            r#"missing required key "id""#,
        ]
    );
}

#[test]
fn parse_multiple_blocks() {
    let (blocks, problems) = parse_src(
        "
# agree: id=a
# agree: end
# agree: id=b against=a mode=total
# agree: end
",
    );
    assert!(problems.is_empty(), "{problems:?}");
    let ids: Vec<_> = blocks.iter().map(|b| b.id.as_str()).collect();
    assert_eq!(ids, ["a", "b"]);
}

#[test]
fn parse_problems() {
    let cases = [
        (
            "unclosed",
            "x\n# agree: id=a\ny\n",
            2,
            r#"no matching "agree: end""#,
        ),
        (
            "end without start",
            "# agree: end\n",
            1,
            r#""agree: end" without an opening"#,
        ),
        (
            "nested start",
            "# agree: id=a\n# agree: id=b\n# agree: end\n",
            1,
            r#"no matching "agree: end""#,
        ),
        (
            "missing colon on start",
            "# agree id=a\n# agree: end\n",
            1,
            "missing colon",
        ),
        (
            "missing colon on end",
            "# agree: id=a\n# agree end\n",
            2,
            "missing colon",
        ),
        (
            "empty marker",
            "# agree:\n# agree: end\n",
            1,
            r#"missing required key "id""#,
        ),
        (
            "missing id",
            "# agree: against=a mode=total\n# agree: end\n",
            1,
            r#"missing required key "id""#,
        ),
        (
            "empty id",
            "# agree: id=\n# agree: end\n",
            1,
            "expected key=value",
        ),
        (
            "not kw",
            "# agree: id=a b\n# agree: end\n",
            1,
            "expected key=value",
        ),
        (
            "bad mode",
            "# agree: id=a against=b mode=exact\n# agree: end\n",
            1,
            r#"unknown mode "exact"; expected one of total, subset, superset, partial"#,
        ),
        (
            "malformed ignore",
            "# agree: id=a against=b mode=total ignore=x,,y\n# agree: end\n",
            1,
            r#"malformed ignore "x,,y"; expected field names separated by commas"#,
        ),
        (
            "ignore with an empty path part",
            "# agree: id=a against=b mode=total ignore=address.\n# agree: end\n",
            1,
            "malformed ignore",
        ),
        (
            "ignore twice",
            "# agree: id=a against=b mode=total ignore=x,x\n# agree: end\n",
            1,
            r#"ignore lists "x" twice"#,
        ),
        (
            "ignore on a root",
            "# agree: id=a ignore=x\n# agree: end\n",
            1,
            r#""ignore" requires "against""#,
        ),
        (
            "unknown key",
            "# agree: id=a colour=red\n# agree: end\n",
            1,
            r#"unknown key "colour""#,
        ),
        (
            "two parents",
            "# agree: id=a against=b against=c mode=total\n# agree: end\n",
            1,
            r#"duplicate key "against""#,
        ),
        (
            "bad id",
            "# agree: id=a..b\n# agree: end\n",
            1,
            r#"invalid id "a..b""#,
        ),
        (
            "bad against",
            "# agree: id=a against=.b mode=total\n# agree: end\n",
            1,
            r#"invalid against ".b""#,
        ),
        (
            "against without mode",
            "# agree: id=a against=b\n# agree: end\n",
            1,
            r#"missing required key "mode""#,
        ),
        (
            "mode without against",
            "# agree: id=a mode=total\n# agree: end\n",
            1,
            r#""mode" requires "against""#,
        ),
        (
            "unknown mode",
            "# agree: id=a against=b mode=loose\n# agree: end\n",
            1,
            r#"unknown mode "loose""#,
        ),
        (
            "self reference",
            "# agree: id=a against=a mode=total\n# agree: end\n",
            1,
            "against itself",
        ),
        (
            "args on end",
            "# agree: id=a\n# agree: end id=a\n",
            2,
            r#""agree: end" takes no arguments"#,
        ),
    ];
    for (name, src, line, substr) in cases {
        let (_, problems) = parse("f.txt", src);
        assert!(
            problems.len() == 1 && problems[0].line == line && problems[0].msg.contains(substr),
            "{name}: got {problems:?}, want one problem on line {line} containing {substr:?}"
        );
    }
}

#[test]
fn parse_reports_every_bad_argument() {
    let (_, problems) = parse_src("# agree: id=a colour=red size=big\n# agree: end\n");
    assert_eq!(problems.len(), 2, "{problems:?}");
}

#[test]
fn parse_keeps_block_with_valid_id_despite_other_problems() {
    // Dropping it would make blocks checked against it report a spurious
    // unknown-id problem as well.
    let (blocks, _) = parse_src("# agree: id=a colour=red\n# agree: end\n");
    assert!(blocks.len() == 1 && blocks[0].id == "a", "{blocks:?}");
}

#[test]
fn problem_display() {
    let p = Problem {
        file: "a.py".into(),
        line: 3,
        msg: "boom".into(),
    };
    assert_eq!(p.to_string(), "a.py:3: boom");
}

#[test]
fn lint_valid_graph() {
    let problems = lint(&[
        root("db.py", 1, "banana.db"),
        child("api.py", 1, "banana.api", "banana.db", Mode::Total),
        child("ui.ts", 1, "banana.ui", "banana.api", Mode::Partial),
    ]);
    assert!(problems.is_empty(), "{problems:?}");
}

#[test]
fn lint_duplicate_id() {
    let problems = lint(&[root("a.py", 3, "x"), root("f.txt", 7, "x")]);
    want_problem(
        &problems,
        7,
        r#"duplicate id "x" (first defined at a.py:3)"#,
    );
}

#[test]
fn lint_unknown_against() {
    let problems = lint(&[child("f.txt", 2, "a", "nope", Mode::Total)]);
    want_problem(
        &problems,
        2,
        r#"against "nope" does not match any block id"#,
    );
}

#[test]
fn parse_every_mode() {
    for mode in Mode::ALL {
        let src = format!(
            "# agree: id=a against=b mode={}\n# agree: end\n",
            mode.as_str()
        );
        let (blocks, problems) = parse_src(&src);
        assert!(problems.is_empty(), "{problems:?}");
        assert_eq!(blocks[0].mode, Some(mode));
    }
}

#[test]
fn parse_ignore() {
    let (blocks, problems) = parse_src(
        "# agree: id=user.api against=user.db mode=superset ignore=password_hash,address.zip\n# agree: end\n",
    );
    assert!(problems.is_empty(), "{problems:?}");
    assert_eq!(blocks[0].ignore, ["password_hash", "address.zip"]);
}

#[test]
fn lint_cycle() {
    // Reported once, at the earliest block in the cycle, starting from it.
    let problems = lint(&[
        child("z.py", 1, "b", "a", Mode::Total),
        child("f.txt", 5, "a", "b", Mode::Partial),
    ]);
    want_problem(&problems, 5, "against forms a cycle: a -> b -> a");
}

#[test]
fn lint_long_cycle_with_tail() {
    // d leads into the cycle but isn't part of it, so only the cycle is
    // reported.
    let problems = lint(&[
        child("f.txt", 1, "d", "b", Mode::Total),
        child("f.txt", 2, "a", "b", Mode::Total),
        child("f.txt", 3, "b", "c", Mode::Total),
        child("f.txt", 4, "c", "a", Mode::Total),
    ]);
    want_problem(&problems, 2, "against forms a cycle: a -> b -> c -> a");
}

#[test]
fn lint_separate_cycles() {
    let problems = lint(&[
        child("f.txt", 1, "a", "b", Mode::Total),
        child("f.txt", 2, "b", "a", Mode::Total),
        child("f.txt", 3, "x", "y", Mode::Total),
        child("f.txt", 4, "y", "x", Mode::Total),
        root("f.txt", 5, "root"),
        child("f.txt", 6, "leaf", "root", Mode::Total),
    ]);
    let lines: Vec<_> = problems.iter().map(|p| p.line).collect();
    assert_eq!(lines, [1, 3], "{problems:?}");
}
