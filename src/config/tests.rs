use std::collections::BTreeSet;
use std::fs;

use tempfile::TempDir;

use super::*;

/// The dotted key of every table and value in a TOML document.
fn keys(table: &toml::Table, prefix: &str, out: &mut BTreeSet<String>) {
    for (k, v) in table {
        let key = if prefix.is_empty() {
            k.clone()
        } else {
            format!("{prefix}.{k}")
        };
        if let toml::Value::Table(t) = v {
            keys(t, &key, out);
        }
        out.insert(key);
    }
}

fn doc_keys(src: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    keys(
        &src.parse::<toml::Table>().expect("valid TOML"),
        "",
        &mut out,
    );
    out
}

/// agree init writes the template, so it must show every key decode
/// understands. Add new keys here, to decode, and to TEMPLATE.
#[test]
fn template_sets_every_key() {
    let want: BTreeSet<String> = [
        "parse",
        "parse.skip_dirs",
        "parse.add_unknown_overrides",
        "check",
        "check.strict",
        "check.exact_names",
        "check.fail_on_skipped_pairs",
        "overrides",
    ]
    .map(String::from)
    .into();
    assert_eq!(doc_keys(TEMPLATE), want);
}

#[test]
fn template_has_no_problems() {
    assert_eq!(decode(TEMPLATE), Ok(defaults()));
}

#[test]
fn defaults_skip_hidden_and_dependency_dirs() {
    let p = defaults().parse;
    for dir in [
        ".git",
        "a/.venv",
        "node_modules",
        "web/node_modules",
        "vendor",
        "api/__pycache__",
    ] {
        assert!(p.skip_dir(dir), "skip_dir({dir:?}) = false, want true");
    }
    for dir in ["web", "backend/models", "vendored"] {
        assert!(!p.skip_dir(dir), "skip_dir({dir:?}) = true, want false");
    }
}

#[test]
fn skip_dir_patterns() {
    let p = Parse {
        skip_dirs: vec!["gen*".into(), "web/dist".into(), "api/*/tmp".into()],
        add_unknown_overrides: true,
    };
    for dir in ["generated", "a/b/gen", "web/dist", "api/v1/tmp"] {
        assert!(p.skip_dir(dir), "skip_dir({dir:?}) = false, want true");
    }
    // A pattern with a slash is anchored to the project root.
    for dir in ["other/web/dist", "web", "api/tmp", "regen"] {
        assert!(!p.skip_dir(dir), "skip_dir({dir:?}) = true, want false");
    }
}

#[test]
fn decode_overrides_defaults() {
    let c =
        decode("[parse]\nskip_dirs = [\"build\"]\n[overrides]\nDecimal = \"number\"\n").unwrap();
    assert_eq!(c.parse.skip_dirs, ["build"]);
    assert_eq!(
        c.overrides["Decimal"],
        Override {
            ty: Some(Type::Number),
            line: 4
        }
    );
}

#[test]
fn decode_keeps_defaults_for_missing_keys() {
    // An agree.toml written before [parse] existed still skips .git.
    assert_eq!(decode("[overrides]\n").unwrap().parse, defaults().parse);
}

#[test]
fn strict_by_default() {
    assert!(defaults().check.strict);
    assert!(decode("").unwrap().check.strict);
}

#[test]
fn decode_strict_off() {
    let c = decode("[check]\nstrict = false\n").unwrap();
    assert!(!c.check.strict);
}

#[test]
fn decode_empty_skip_dirs_scans_everything() {
    let c = decode("[parse]\nskip_dirs = []\n").unwrap();
    assert!(!c.parse.skip_dir(".git"));
}

/// The problems decode reports, as "line N: msg" lines.
fn problems(src: &str) -> String {
    let problems = decode(src).expect_err("decode succeeded");
    problems
        .iter()
        .map(|p| match p.line {
            Some(n) => format!("line {n}: {p}"),
            None => p.to_string(),
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn decode_rejects_bad_config() {
    let cases = [
        (
            "[parse]\nskip_dirs = [\"a\" \"b\"]\n",
            "line 2: missing comma between array elements",
        ),
        ("[parse\n", "line 1: unclosed table"),
        (
            "[parsing]\nskip_dirs = []\n",
            r#"line 1: unknown key "parsing""#,
        ),
        (
            "[parse]\nskip_dir = []\n",
            r#"line 2: unknown key "parse.skip_dir""#,
        ),
        (
            "[check]\nstrictt = true\n",
            r#"line 2: unknown key "check.strictt""#,
        ),
        (
            "[parse]\nskip_dirs = [\"[\"]\n",
            r#"line 2: parse.skip_dirs: invalid glob "[""#,
        ),
        (
            "[parse]\nskip_dirs = [\n  \"ok\",\n  \"\",\n]\n",
            r#"line 4: parse.skip_dirs: invalid glob """#,
        ),
    ];
    for (src, want) in cases {
        let got = problems(src);
        assert!(
            got.starts_with(want),
            "{src:?}: got {got:?}, want prefix {want:?}"
        );
    }
}

/// Type errors describe the mismatch in TOML terms.
#[test]
fn decode_describes_type_mismatches() {
    let cases = [
        (
            "[parse]\nskip_dirs = \"vendor\"\n",
            "line 2: parse.skip_dirs: expected a list of strings, got a string",
        ),
        (
            "[parse]\nskip_dirs = [\"a\", 1]\n",
            "line 2: parse.skip_dirs: expected a list of strings, got a list containing an integer",
        ),
        (
            "parse = 1\n",
            "line 1: parse: expected a table, got an integer",
        ),
        (
            "check = true\n",
            "line 1: check: expected a table, got a boolean",
        ),
        (
            "[check]\nstrict = \"yes\"\n",
            "line 2: check.strict: expected a boolean, got a string",
        ),
        (
            "[parse]\nadd_unknown_overrides = \"yes\"\n",
            "line 2: parse.add_unknown_overrides: expected a boolean, got a string",
        ),
        (
            "overrides = \"x\"\n",
            "line 1: overrides: expected a table, got a string",
        ),
        (
            "[overrides]\nDecimal = 1.5\n",
            "line 2: overrides.Decimal: expected a string, got a float",
        ),
        (
            "[overrides]\nDecimal = true\n",
            "line 2: overrides.Decimal: expected a string, got a boolean",
        ),
        (
            "[overrides]\nDecimal = 2026-01-01\n",
            "line 2: overrides.Decimal: expected a string, got a date",
        ),
        (
            "[overrides]\nDecimal = 07:32:00\n",
            "line 2: overrides.Decimal: expected a string, got a time",
        ),
        (
            "[overrides]\nDecimal = 2026-01-01T07:32:00Z\n",
            "line 2: overrides.Decimal: expected a string, got a date-time",
        ),
        (
            "[overrides]\nDecimal = [\"number\"]\n",
            "line 2: overrides.Decimal: expected a string, got a list",
        ),
        (
            "[overrides.Decimal]\nx = \"number\"\n",
            "overrides.Decimal: expected a string, got a table",
        ),
    ];
    for (src, want) in cases {
        let got = problems(src);
        assert!(
            got.ends_with(want),
            "{src:?}: got {got:?}, want suffix {want:?}"
        );
    }
}

#[test]
fn decode_reports_every_problem_in_file_order() {
    let got = problems("[parse]\nskip_dir = []\nskip_dirs = [\"[\"]\n\n[overide]\n");
    assert_eq!(
        got,
        "line 2: unknown key \"parse.skip_dir\"\nline 3: parse.skip_dirs: invalid glob \"[\"\nline 5: unknown key \"overide\""
    );
}

#[test]
fn load_missing_file_asks_for_init() {
    let dir = TempDir::new().unwrap();
    let err = load(&dir.path().join(FILE)).unwrap_err().to_string();
    assert!(
        err.contains("agree.toml not found") && err.contains("agree init"),
        "err = {err}"
    );
}

#[test]
fn load_names_file_on_every_error_line() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join(FILE);
    fs::write(&path, "[parse]\nskip_dir = []\nskip_dirs = [\"[\"]\n").unwrap();
    let err = load(&path).unwrap_err().to_string();
    // Same file:line: format as block problems, so editors can jump to them.
    let p = path.display();
    assert_eq!(
        err,
        format!(
            "{p}:2: unknown key \"parse.skip_dir\"\n{p}:3: parse.skip_dirs: invalid glob \"[\""
        )
    );
}

#[test]
fn load_valid_file() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join(FILE);
    fs::write(&path, TEMPLATE).unwrap();
    assert_eq!(load(&path).unwrap(), defaults());
}

#[test]
fn load_unreadable_file() {
    // A directory in place of the file can't be read.
    let dir = TempDir::new().unwrap();
    assert!(load(dir.path()).is_err());
}

#[test]
fn decode_reports_type_errors_in_file_order() {
    // The unknown key is found first, but line 1 must still come first.
    let got = problems("parse = 3\nfoo = 1\n");
    assert_eq!(
        got,
        "line 1: parse: expected a table, got an integer\nline 2: unknown key \"foo\""
    );
}

#[test]
fn decode_override_values() {
    let c = decode(
        "[overrides]\nA = \"string\"\nB = \"number\"\nC = \"boolean\"\nD = \"\"\n\"Foo.Bar\" = \"string\"\n",
    )
    .unwrap();
    let got: Vec<_> = c
        .overrides
        .iter()
        .map(|(name, o)| (name.as_str(), o.ty.clone(), o.line))
        .collect();
    assert_eq!(
        got,
        [
            ("A", Some(Type::String), 2),
            ("B", Some(Type::Number), 3),
            ("C", Some(Type::Boolean), 4),
            ("D", None, 5),
            ("Foo.Bar", Some(Type::String), 6),
        ]
    );
}

#[test]
fn decode_rejects_unknown_override_value() {
    assert_eq!(
        problems("[overrides]\nDecimal = \"float\"\n"),
        "line 2: overrides.Decimal: expected \"string\", \"number\", \"boolean\" or \"\" \
         (not filled in yet), got \"float\""
    );
}

#[test]
fn overrides_must_be_last_when_adding_unknowns() {
    let src = "[overrides]\nA = \"string\"\n\n[check]\nstrict = true\n";
    assert_eq!(
        problems(src),
        "line 4: [check] comes after [overrides], which must be the last table so agree can \
         add unknown types to it; move it above [overrides] or set \
         parse.add_unknown_overrides = false"
    );
    // Fine when agree won't write to the file.
    let src = format!("[parse]\nadd_unknown_overrides = false\n{src}");
    assert!(decode(&src).is_ok());
}

#[test]
fn overrides_header_may_have_a_comment() {
    assert!(decode("[overrides] # types\nA = \"string\"\n").is_ok());
}

#[test]
fn add_overrides_appends_empty_entries() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join(FILE);
    fs::write(&path, TEMPLATE).unwrap();
    add_overrides(
        &path,
        &[
            "NonEmptySlice".to_string(),
            "Foo.Bar".to_string(),
            "Record<string, X>".to_string(),
        ],
    )
    .unwrap();
    let src = fs::read_to_string(&path).unwrap();
    assert_eq!(
        src,
        format!(
            "{TEMPLATE}NonEmptySlice = \"\"\n\"Foo.Bar\" = \"\"\n\"Record<string, X>\" = \"\"\n"
        )
    );
    // The result decodes, with each entry not filled in yet.
    let c = decode(&src).unwrap();
    assert_eq!(c.overrides["Foo.Bar"].ty, None);
    assert_eq!(c.overrides.len(), 3);
}

#[test]
fn add_overrides_adds_header_and_newline() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join(FILE);
    fs::write(&path, "[check]\nstrict = false").unwrap();
    add_overrides(&path, &["A".to_string()]).unwrap();
    assert_eq!(
        fs::read_to_string(&path).unwrap(),
        "[check]\nstrict = false\n\n[overrides]\nA = \"\"\n"
    );
}

#[test]
fn exact_names_off_by_default() {
    assert!(!defaults().check.exact_names);
    assert!(
        decode("[check]\nexact_names = true\n")
            .unwrap()
            .check
            .exact_names
    );
    assert_eq!(
        problems("[check]\nexact_names = 1\n"),
        "line 2: check.exact_names: expected a boolean, got an integer"
    );
}

/// A type wrapped over several lines must still be written as a one-line key,
/// since TOML doesn't allow multi-line keys.
#[test]
fn add_overrides_writes_multiline_names_on_one_line() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join(FILE);
    fs::write(&path, TEMPLATE).unwrap();
    let names = [
        "Record<\n  string,\n  number\n>".to_string(),
        "Pick<\r\n\t\"a\\b\",\r\n>".to_string(),
    ];
    add_overrides(&path, &names).unwrap();
    let src = fs::read_to_string(&path).unwrap();
    assert_eq!(src.lines().count(), TEMPLATE.lines().count() + names.len());
    // Each key reads back as the type exactly as written, so it still matches.
    let config = decode(&src).unwrap();
    for name in &names {
        assert!(config.overrides.contains_key(name), "{name:?} in:\n{src}");
    }
}

#[test]
fn skipped_pair_policy_requires_a_boolean() {
    assert_eq!(
        problems("[check]\nfail_on_skipped_pairs = 1\n"),
        "line 2: check.fail_on_skipped_pairs: expected a boolean, got an integer"
    );
}
