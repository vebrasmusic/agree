use super::*;

fn problem(file: &str, line: usize, msg: &str) -> Problem {
    Problem {
        file: file.into(),
        line,
        msg: msg.into(),
    }
}

/// Runs report and returns what it printed and its error, if any.
fn run_report(strict: bool, problems: Vec<Problem>, warnings: Vec<Problem>) -> (String, String) {
    let mut out = Vec::new();
    let err = match report(&mut out, strict, problems, warnings) {
        Ok(()) => String::new(),
        Err(e) => e.to_string(),
    };
    (String::from_utf8(out).unwrap(), err)
}

#[test]
fn nothing_to_report() {
    assert_eq!(
        run_report(true, vec![], vec![]),
        (String::new(), String::new())
    );
}

#[test]
fn strict_warnings_fail() {
    let (out, err) = run_report(
        true,
        vec![],
        vec![problem("a.ts", 3, "unknown type \"Foo\"")],
    );
    assert_eq!(out, "a.ts:3: unknown type \"Foo\"\n");
    assert_eq!(
        err,
        "found 1 problem(s), including 1 warning(s) that fail because check.strict is on in agree.toml"
    );
}

#[test]
fn lax_warnings_pass() {
    let (out, err) = run_report(
        false,
        vec![],
        vec![problem("a.ts", 3, "unknown type \"Foo\"")],
    );
    assert_eq!(out, "a.ts:3: warning: unknown type \"Foo\"\n");
    assert_eq!(err, "");
}

#[test]
fn lax_warnings_print_before_problems() {
    let (out, err) = run_report(
        false,
        vec![problem("b.py", 1, "bad"), problem("a.py", 9, "worse")],
        vec![problem("z.ts", 2, "odd")],
    );
    assert_eq!(out, "z.ts:2: warning: odd\na.py:9: worse\nb.py:1: bad\n");
    assert_eq!(err, "found 2 problem(s)");
}

#[test]
fn strict_sorts_warnings_in_with_problems() {
    let (out, err) = run_report(
        true,
        vec![problem("b.py", 1, "bad")],
        vec![problem("a.ts", 2, "odd")],
    );
    assert_eq!(out, "a.ts:2: odd\nb.py:1: bad\n");
    assert!(
        err.starts_with("found 2 problem(s), including 1 warning(s)"),
        "{err}"
    );
}
