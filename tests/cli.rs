//! End-to-end tests: run the real agree binary in temp directories, so they
//! observe the same output and exit codes that CI would.

use std::fs;
use std::path::Path;
use std::process::Command;

use agree::config;
use tempfile::TempDir;

/// Runs agree in dir and returns its stdout followed by its stderr, and its
/// exit code.
fn agree_in(dir: &Path, args: &[&str]) -> (String, i32) {
    let out = Command::new(env!("CARGO_BIN_EXE_agree"))
        .args(args)
        .current_dir(dir)
        .output()
        .expect("running agree");
    let text =
        String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr);
    (
        text,
        out.status.code().expect("agree was killed by a signal"),
    )
}

/// Runs agree in a fresh, empty temp directory.
fn agree(args: &[&str]) -> (String, i32) {
    let dir = TempDir::new().unwrap();
    agree_in(dir.path(), args)
}

/// Creates each file (path relative to dir) with the given content.
fn write_files(dir: &Path, files: &[(&str, &str)]) {
    for (name, content) in files {
        let path = dir.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }
}

#[test]
fn no_args_exits_zero() {
    let (out, code) = agree(&[]);
    assert_eq!(code, 0, "output:\n{out}");
}

#[test]
fn unknown_command_fails() {
    let (out, code) = agree(&["not-a-command"]);
    assert_ne!(code, 0, "output:\n{out}");
}

#[test]
fn check_command_is_gone() {
    let (out, code) = agree(&["check"]);
    assert_ne!(code, 0, "output:\n{out}");
}

/// A temp directory containing the default agree.toml and the given files.
fn project(files: &[(&str, &str)]) -> TempDir {
    let dir = TempDir::new().unwrap();
    write_files(dir.path(), &[("agree.toml", config::TEMPLATE)]);
    write_files(dir.path(), files);
    dir
}

#[test]
fn run_without_config_asks_for_init() {
    let dir = TempDir::new().unwrap();
    write_files(dir.path(), &[("a.py", "# agree: id=a\n")]);
    let (out, code) = agree_in(dir.path(), &["run"]);
    assert_ne!(code, 0, "output:\n{out}");
    assert!(
        out.contains("agree.toml not found") && out.contains("agree init"),
        "output:\n{out}"
    );
    assert!(
        !out.contains("a.py"),
        "run scanned files without a config:\n{out}"
    );
}

#[test]
fn run_with_no_blocks_succeeds() {
    let dir = project(&[]);
    let (out, code) = agree_in(dir.path(), &["run"]);
    assert_eq!(code, 0, "output:\n{out}");
    // agree.toml itself is the one file scanned.
    assert_eq!(
        out,
        "Scanned 1 file and found 0 agree blocks in 0 files. Checked 0 pairs.\n"
    );
}

/// Two TypeScript files and one Python file, which agree can't read yet.
fn gather_project() -> TempDir {
    project(&[
        (
            "web/address.ts",
            "// agree: id=address.ui\ninterface Address { city: string }\n// agree: end\n",
        ),
        (
            "web/user.ts",
            "// agree: id=user.ui\ninterface User { name: string }\n// agree: end\n\
             // agree: id=user.form against=user.ui mode=partial\ninterface UserForm { name: string }\n// agree: end\n",
        ),
        (
            "backend/schemas.py",
            "# agree: id=user.api\nclass User(BaseModel):\n    name: str\n# agree: end\n",
        ),
        ("README.md", "No blocks here.\n"),
    ])
}

#[test]
fn run_summarizes_what_it_found() {
    let dir = gather_project();
    let (out, code) = agree_in(dir.path(), &["run"]);
    assert_eq!(code, 0, "output:\n{out}");
    assert_eq!(
        out,
        "Scanned 5 files and found 4 agree blocks in 3 files. \
         Skipped 1 in files agree can't read yet. \
         Checked 1 pair.\n"
    );
}

#[test]
fn run_verbose_lists_files_with_blocks() {
    let dir = gather_project();
    let (out, code) = agree_in(dir.path(), &["run", "-v"]);
    assert_eq!(code, 0, "output:\n{out}");
    assert_eq!(
        out,
        "\
backend/schemas.py: 1 block (skipped: agree can't read this file type yet)
web/address.ts: 1 block (TypeScript)
  address.ui: Address (line 2, grammar=native)
  └── city: string
web/user.ts: 2 blocks (TypeScript)
  user.ui: User (line 2, grammar=native)
  └── name: string
  user.form: UserForm (line 5, grammar=native)
  └── name: string
Scanned 5 files and found 4 agree blocks in 3 files. Skipped 1 in files agree can't read yet. Checked 1 pair.
"
    );
}

#[test]
fn strict_reports_each_unreadable_pair() {
    let dir = project(&[
        (
            "backend/models.py",
            "# agree: id=banana.db\nclass Banana(Base):\n    name = Column(String)\n# agree: end\n",
        ),
        (
            "backend/schemas.py",
            "# agree: id=banana.api against=banana.db mode=partial\nclass Banana(BaseModel):\n    name: str\n# agree: end\n",
        ),
        (
            "web/banana.ts",
            "// agree: id=banana.ui against=banana.api mode=total\nexport interface Banana { name: string }\n// agree: end\n",
        ),
    ]);
    let (out, code) = agree_in(dir.path(), &["run"]);
    assert_ne!(code, 0, "{out}");
    assert!(
        out.contains("backend/schemas.py:1: skipped pair banana.api against banana.db"),
        "{out}"
    );
    assert!(
        out.contains("web/banana.ts:1: skipped pair banana.ui against banana.api"),
        "{out}"
    );
    assert!(out.contains("check.strict"), "{out}");
}

#[test]
fn run_reports_lint_problems_with_locations() {
    let dir = project(&[
        ("a.py", "x = 1\n# agree: id=banana.db\nclass Banana: ...\n"),
        (
            "sub/b.ts",
            "// agree: id=banana.api against=banana.dbb mode=total\n// agree: end\n// agree: id=banana.ui mode=total\n// agree: end\n",
        ),
    ]);
    let (out, code) = agree_in(dir.path(), &["run"]);
    assert_ne!(code, 0, "output:\n{out}");
    for want in [
        "a.py:2: block has no matching \"agree: end\"",
        r#"sub/b.ts:1: against "banana.dbb" does not match any block id"#,
        r#"sub/b.ts:3: "mode" requires "against""#,
        "Error: found 3 problem(s)",
    ] {
        assert!(
            out.contains(want),
            "output does not contain {want:?}:\n{out}"
        );
    }
}

#[test]
fn run_reports_cycle_across_files() {
    let dir = project(&[
        (
            "api.py",
            "# agree: id=banana.api against=banana.ui mode=total\n# agree: end\n",
        ),
        (
            "ui.ts",
            "// agree: id=banana.ui against=banana.api mode=partial\n// agree: end\n",
        ),
    ]);
    let (out, code) = agree_in(dir.path(), &["run"]);
    assert_ne!(code, 0, "output:\n{out}");
    let want = "api.py:1: against forms a cycle: banana.api -> banana.ui -> banana.api";
    assert!(
        out.contains(want),
        "output does not contain {want:?}:\n{out}"
    );
}

#[test]
fn run_skips_hidden_and_dependency_dirs() {
    let dir = project(&[
        (".git/x.py", "# agree: id=a\n"),
        ("node_modules/lib/x.ts", "// agree: id=a\n"),
        (".venv/lib/site/x.py", "# agree: id=a\n"),
    ]);
    let (out, code) = agree_in(dir.path(), &["run"]);
    assert_eq!(code, 0, "output:\n{out}");
}

#[test]
fn run_skips_binary_files() {
    let dir = project(&[("blob.bin", "\0# agree: id=a\n")]);
    let (out, code) = agree_in(dir.path(), &["run"]);
    assert_eq!(code, 0, "output:\n{out}");
}

#[test]
fn run_rejects_mistructured_config_before_scanning() {
    let dir = TempDir::new().unwrap();
    write_files(
        dir.path(),
        &[
            ("agree.toml", "[parse]\nskip_dir = []\n"),
            ("a.py", "# agree: id=a\n"),
        ],
    );
    let (out, code) = agree_in(dir.path(), &["run"]);
    assert_ne!(code, 0, "output:\n{out}");
    assert!(
        out.contains(r#"agree.toml:2: unknown key "parse.skip_dir""#),
        "output:\n{out}"
    );
    assert!(
        !out.contains("a.py"),
        "run scanned files despite a bad config:\n{out}"
    );
}

#[test]
fn run_uses_configured_skip_dirs() {
    let dir = TempDir::new().unwrap();
    write_files(
        dir.path(),
        &[
            ("agree.toml", "[parse]\nskip_dirs = [\"generated\"]\n"),
            ("api/generated/x.py", "# agree: id=a\n"),
            (".hidden/y.py", "# agree: id=b\n"),
        ],
    );
    let (out, code) = agree_in(dir.path(), &["run"]);
    assert_ne!(code, 0, "output:\n{out}");
    assert!(
        !out.contains("generated"),
        "run scanned a skipped directory:\n{out}"
    );
    // The user's list replaces the defaults, so hidden dirs are scanned again.
    assert!(
        out.contains(".hidden/y.py:1:"),
        "run did not scan .hidden:\n{out}"
    );
}

/// A small contract graph shared by the graph command tests.
const GRAPH_PROJECT: &[(&str, &str)] = &[
    (
        "backend/models.py",
        "# agree: id=banana.db\nclass Banana(Base): ...\n# agree: end\n",
    ),
    (
        "backend/schemas.py",
        "x = 1\n# agree: id=banana.api against=banana.db mode=total\nclass Banana(BaseModel): ...\n# agree: end\n",
    ),
    (
        "web/banana.ts",
        "// agree: id=banana.ui against=banana.api mode=partial\nexport const Banana = z.object({})\n// agree: end\n",
    ),
    (
        "admin/forms.py",
        "# agree: id=banana.admin against=banana.db mode=partial\n# agree: end\n",
    ),
];

#[test]
fn graph_table_mode() {
    let dir = project(GRAPH_PROJECT);
    let (out, code) = agree_in(dir.path(), &["graph", "--mode", "table"]);
    assert_eq!(code, 0, "output:\n{out}");
    // Rows follow the trees: each parent before its children.
    assert_eq!(
        out,
        "\
ID            AGAINST     MODE     LOCATION
banana.db     -           -        backend/models.py:1-3
banana.admin  banana.db   partial  admin/forms.py:1-2
banana.api    banana.db   total    backend/schemas.py:2-4
banana.ui     banana.api  partial  web/banana.ts:1-3
"
    );
}

#[test]
fn graph_mode_is_default() {
    let dir = project(GRAPH_PROJECT);
    let (default, code) = agree_in(dir.path(), &["graph"]);
    assert_eq!(code, 0, "output:\n{default}");
    let (explicit, _) = agree_in(dir.path(), &["graph", "--mode", "graph"]);
    assert_eq!(default, explicit);
    assert_eq!(
        default,
        "\
banana.db                   backend/models.py:1
├── banana.admin   partial  admin/forms.py:1
└── banana.api     total    backend/schemas.py:2
    └── banana.ui  partial  web/banana.ts:1
"
    );
}

#[test]
fn graph_rejects_unknown_mode() {
    let dir = project(&[]);
    let (out, code) = agree_in(dir.path(), &["graph", "--mode", "pie"]);
    assert_ne!(code, 0, "output:\n{out}");
    assert!(
        out.contains("invalid value 'pie'") && out.contains("[possible values: graph, table]"),
        "output does not explain the bad mode:\n{out}"
    );
}

#[test]
fn graph_with_no_blocks() {
    for mode in ["graph", "table"] {
        let dir = project(&[]);
        let (out, code) = agree_in(dir.path(), &["graph", "--mode", mode]);
        assert_eq!(
            (code, out.as_str()),
            (0, "No agree blocks found.\n"),
            "--mode {mode}"
        );
    }
}

#[test]
fn graph_fails_on_lint_problems() {
    let dir = project(&[(
        "a.py",
        "# agree: id=a against=b mode=total\n# agree: end\n# agree: id=b against=a mode=total\n# agree: end\n",
    )]);
    let (out, code) = agree_in(dir.path(), &["graph"]);
    assert_ne!(code, 0, "output:\n{out}");
    assert!(
        out.contains("a.py:1: against forms a cycle"),
        "output:\n{out}"
    );
}

#[test]
fn graph_without_config_asks_for_init() {
    let (out, code) = agree(&["graph"]);
    assert!(
        code != 0 && out.contains("agree init"),
        "exit {code}, output:\n{out}"
    );
}

#[test]
fn init_writes_template() {
    let dir = TempDir::new().unwrap();
    let (out, code) = agree_in(dir.path(), &["init"]);
    assert_eq!((code, out.as_str()), (0, "Created agree.toml\n"));
    assert_eq!(
        fs::read_to_string(dir.path().join("agree.toml")).unwrap(),
        config::TEMPLATE
    );
}

#[test]
fn init_then_run_succeeds() {
    let dir = TempDir::new().unwrap();
    write_files(dir.path(), &[(".git/x.py", "# agree: id=a\n")]);
    let (out, code) = agree_in(dir.path(), &["init"]);
    assert_eq!(code, 0, "init output:\n{out}");
    let (out, code) = agree_in(dir.path(), &["run"]);
    assert_eq!(code, 0, "run output:\n{out}");
}

#[test]
fn init_does_not_overwrite_existing_config() {
    let dir = TempDir::new().unwrap();
    let existing = "[overrides]\nDecimal = \"number\"\n";
    write_files(dir.path(), &[("agree.toml", existing)]);
    let (out, code) = agree_in(dir.path(), &["init"]);
    assert_ne!(code, 0, "output:\n{out}");
    assert!(out.contains("agree.toml already exists"), "output:\n{out}");
    assert_eq!(
        fs::read_to_string(dir.path().join("agree.toml")).unwrap(),
        existing
    );
}

#[cfg(unix)]
#[test]
fn run_names_unreadable_file() {
    use std::os::unix::fs::PermissionsExt;
    let dir = project(&[("web/secret.ts", "x\n")]);
    let path = dir.path().join("web/secret.ts");
    fs::set_permissions(&path, fs::Permissions::from_mode(0o000)).unwrap();
    if fs::read(&path).is_ok() {
        return; // running as root, so permissions don't apply
    }
    let (out, code) = agree_in(dir.path(), &["run"]);
    assert_ne!(code, 0, "output:\n{out}");
    assert!(
        out.contains("reading web/secret.ts: Permission denied"),
        "output:\n{out}"
    );
}

/// A block using a type that nothing declares.
fn project_with_unknown_type() -> TempDir {
    project(&[(
        "web/a.ts",
        "// agree: id=a\ninterface A {\n  items: NonEmptySlice;\n  name: string;\n}\n// agree: end\n",
    )])
}

#[test]
fn unknown_types_are_added_to_overrides() {
    let dir = project_with_unknown_type();
    let (out, code) = agree_in(dir.path(), &["run"]);
    assert_ne!(code, 0, "strict mode fails on unknown types:\n{out}");
    assert!(
        out.contains(r#"web/a.ts:3: a: items: unknown type "NonEmptySlice""#),
        "output:\n{out}"
    );
    assert!(
        out.contains("Added 1 unknown type to [overrides] in agree.toml: NonEmptySlice."),
        "output:\n{out}"
    );
    let toml_path = dir.path().join("agree.toml");
    let toml = fs::read_to_string(&toml_path).unwrap();
    assert!(
        toml.ends_with("[overrides]\nNonEmptySlice = \"\"\n"),
        "agree.toml:\n{toml}"
    );

    // Next run: reported once, as an override to fill in, and not re-added.
    let (out, code) = agree_in(dir.path(), &["run"]);
    assert_ne!(code, 0, "output:\n{out}");
    let line = toml.lines().count();
    assert!(
        out.contains(&format!(
            r#"agree.toml:{line}: override "NonEmptySlice" hasn't been filled in"#
        )),
        "output:\n{out}"
    );
    assert!(!out.contains("unknown type"), "output:\n{out}");
    assert_eq!(fs::read_to_string(&toml_path).unwrap(), toml);

    // Filled in: passes.
    fs::write(
        &toml_path,
        toml.replace("NonEmptySlice = \"\"", "NonEmptySlice = \"string\""),
    )
    .unwrap();
    let (out, code) = agree_in(dir.path(), &["run", "-v"]);
    assert_eq!(code, 0, "output:\n{out}");
    assert!(out.contains("├── items: string"), "output:\n{out}");
}

#[test]
fn unknown_types_are_warnings_when_not_strict() {
    let dir = project_with_unknown_type();
    let toml_path = dir.path().join("agree.toml");
    let toml = fs::read_to_string(&toml_path)
        .unwrap()
        .replace("strict = true", "strict = false");
    fs::write(&toml_path, toml).unwrap();
    let (out, code) = agree_in(dir.path(), &["run"]);
    assert_eq!(code, 0, "output:\n{out}");
    assert!(
        out.contains(r#"web/a.ts:3: warning: a: items: unknown type "NonEmptySlice""#),
        "output:\n{out}"
    );
}

#[test]
fn unknown_types_are_not_added_when_turned_off() {
    let dir = project_with_unknown_type();
    let toml_path = dir.path().join("agree.toml");
    let toml = fs::read_to_string(&toml_path).unwrap().replace(
        "add_unknown_overrides = true",
        "add_unknown_overrides = false",
    );
    fs::write(&toml_path, &toml).unwrap();
    let (out, code) = agree_in(dir.path(), &["run"]);
    assert_ne!(code, 0, "output:\n{out}");
    assert!(!out.contains("Added"), "output:\n{out}");
    assert_eq!(fs::read_to_string(&toml_path).unwrap(), toml);
}

#[test]
fn run_verbose_prints_shape_trees() {
    let dir = project(&[
        (
            "web/address.ts",
            "// agree: id=address.ui\ninterface Address { city: string }\n// agree: end\n",
        ),
        (
            "web/user.ts",
            "\
// agree: id=user.ui
export interface User {
  createdAt: Date;
  isAdmin: boolean;
  tags: string[];
  spouse: User | null;
  address?: Address;
  settings: {
    theme: string;
    notifications: { email: boolean; sms?: boolean | null };
  };
  orders: Array<{ orderId: string; total: number }>;
}
// agree: end
",
        ),
    ]);
    let (out, code) = agree_in(dir.path(), &["run", "-v"]);
    assert_eq!(code, 0, "output:\n{out}");
    assert_eq!(
        out,
        "\
web/address.ts: 1 block (TypeScript)
  address.ui: Address (line 2, grammar=native)
  └── city: string
web/user.ts: 1 block (TypeScript)
  user.ui: User (line 2, grammar=native)
  ├── createdAt: string
  ├── isAdmin: boolean
  ├── tags: list of string
  ├── spouse: → user.ui (nullable)
  ├── address: → address.ui (optional)
  ├── settings: object
  │   ├── theme: string
  │   └── notifications: object
  │       ├── email: boolean
  │       └── sms: boolean (optional, nullable)
  └── orders: list of object
      ├── orderId: string
      └── total: number
Scanned 3 files and found 2 agree blocks in 2 files. Checked 0 pairs.
"
    );
}

/// Two TypeScript Address models, and a User whose address field is
/// address_line.
fn colliding_addresses(address_line: &str) -> TempDir {
    project(&[
        (
            "web/shipping.ts",
            "// agree: id=shipping.address.ui\ninterface Address { street: string; city: string }\n// agree: end\n",
        ),
        (
            "web/billing.ts",
            "// agree: id=billing.address.ui\ninterface Address { street: string; vatNumber: string }\n// agree: end\n",
        ),
        (
            "web/user.ts",
            &format!(
                "import {{ Address }} from './shipping';\n\n// agree: id=user.ui\ninterface User {{\n  name: string;\n  {address_line}\n}}\n// agree: end\n"
            ),
        ),
    ])
}

#[test]
fn ambiguous_names_ask_for_a_ref() {
    let dir = colliding_addresses("address: Address;");
    let (out, code) = agree_in(dir.path(), &["run"]);
    assert_ne!(code, 0, "output:\n{out}");
    assert!(
        out.contains(
            r#"web/user.ts:6: user.ui: address: "Address" matches 2 agree blocks: billing.address.ui (web/billing.ts:2), shipping.address.ui (web/shipping.ts:2); add // agree: ref=<id> to the field to pick one"#
        ),
        "output:\n{out}"
    );
    // Ambiguous isn't unknown, so it isn't added to [overrides].
    assert!(!out.contains("Added"), "output:\n{out}");
}

#[test]
fn field_ref_resolves_ambiguous_names() {
    let dir = colliding_addresses(
        "address: Address | null; // agree: ref=shipping.address.ui skip=flags",
    );
    let (out, code) = agree_in(dir.path(), &["run", "-v"]);
    assert_eq!(code, 0, "output:\n{out}");
    assert!(
        out.contains("  └── address: → shipping.address.ui (nullable, flags not checked)\n"),
        "output:\n{out}"
    );
}

#[test]
fn field_ref_mistakes_are_reported() {
    let dir = colliding_addresses("address: Address; // agree: ref=nope");
    let (out, code) = agree_in(dir.path(), &["run"]);
    assert_ne!(code, 0, "output:\n{out}");
    assert!(
        out.contains(
            r#"web/user.ts:6: user.ui: address: ref=nope, but block "nope" doesn't exist"#
        ),
        "output:\n{out}"
    );
}

#[test]
fn run_reports_drift() {
    let dir = project(&[
        (
            "web/api.ts",
            "\
// agree: id=user.api
export interface UserResponse {
  id: string;
  email: string;
  address: { city: string; zip: string };
}
// agree: end
",
        ),
        (
            "web/ui.ts",
            "\
// agree: id=user.ui against=user.api mode=total
interface User {
  id: number;
  address: { city: string; zip: number };
}
// agree: end
",
        ),
    ]);
    let (out, code) = agree_in(dir.path(), &["run"]);
    assert_ne!(code, 0, "output:\n{out}");
    assert_eq!(
        out,
        "\
web/ui.ts:2: user.ui: email: missing, but total against user.api needs it (web/api.ts:4); add it, or list it in ignore=
web/ui.ts:3: user.ui: id: number here, but string in user.api (web/api.ts:3)
web/ui.ts:4: user.ui: address.zip: number here, but string in user.api (web/api.ts:5)
Error: found 3 problem(s)
"
    );
}

/// The api leaves the db's password hash out on purpose; a new db column
/// it forgot still fails.
#[test]
fn run_catches_a_forgotten_new_field() {
    let db = "\
// agree: id=user.db
interface UserRow {
  id: string;
  email: string;
  passwordHash: string;
}
// agree: end
";
    let api = "\
// agree: id=user.api against=user.db mode=superset ignore=passwordHash
interface User {
  id: string;
  email: string;
  displayName: string;
}
// agree: end
";
    let dir = project(&[("db.ts", db), ("api.ts", api)]);
    let (out, code) = agree_in(dir.path(), &["run"]);
    assert_eq!(code, 0, "output:\n{out}");
    assert!(out.ends_with("Checked 1 pair.\n"), "output:\n{out}");

    let db = db.replace(
        "  passwordHash: string;\n",
        "  passwordHash: string;\n  phone: string;\n",
    );
    write_files(dir.path(), &[("db.ts", &db)]);
    let (out, code) = agree_in(dir.path(), &["run"]);
    assert_ne!(code, 0, "output:\n{out}");
    assert!(
        out.contains(
            "api.ts:2: user.api: phone: missing, but superset against user.db needs it (db.ts:6)"
        ),
        "output:\n{out}"
    );
}

#[test]
fn non_strict_warns_about_skipped_pairs() {
    let dir = project(&[
        (
            "backend/schemas.py",
            "# agree: id=user.api\nclass User(BaseModel):\n    id: str\n# agree: end\n",
        ),
        (
            "web/user.ts",
            "// agree: id=user.ui against=user.api mode=total\ninterface User { id: string }\n// agree: end\n",
        ),
    ]);
    write_files(dir.path(), &[("agree.toml", "[check]\nstrict = false\n")]);
    let (out, code) = agree_in(dir.path(), &["run"]);
    assert_eq!(code, 0, "output:\n{out}");
    assert!(
        out.contains("web/user.ts:1: warning: skipped pair user.ui against user.api"),
        "{out}"
    );
    assert!(
        out.ends_with("Checked 0 pairs; skipped 1 pair where agree can't read one side yet.\n"),
        "output:\n{out}"
    );
}

/// A db/api/ui chain with references, a self-reference, a list, an inline
/// object and a block in a file agree can't read.
fn graph_verbose_project() -> TempDir {
    project(&[
        (
            "db.ts",
            "// agree: id=address.db\ninterface AddressRow { city: string }\n// agree: end\n",
        ),
        (
            "api.ts",
            "\
// agree: id=address.api against=address.db mode=total
interface Address { city: string }
// agree: end
// agree: id=user.api
interface User {
  home: Address;
  manager: User | null;
  past: Address[];
  prefs: { billing: Address };
}
// agree: end
",
        ),
        (
            "user.py",
            "# agree: id=user.py against=user.api mode=partial\nclass User(BaseModel):\n    id: str\n# agree: end\n",
        ),
    ])
}

#[test]
fn graph_verbose_shows_what_models_use() {
    let dir = graph_verbose_project();
    let (out, code) = agree_in(dir.path(), &["graph", "-v"]);
    assert_eq!(code, 0, "output:\n{out}");
    assert_eq!(
        out,
        "\
address.db                db.ts:1
└── address.api  total    api.ts:1

user.api                  api.ts:4
│   · home → address.api
│   · manager → user.api ↺
│   · past[] → address.api
│   · prefs.billing → address.api
└── user.py      partial  user.py:1
        · (model not read; see agree run)
"
    );
}

#[test]
fn graph_table_verbose_adds_a_uses_column() {
    let dir = graph_verbose_project();
    let (out, code) = agree_in(dir.path(), &["graph", "--mode", "table", "--verbose"]);
    assert_eq!(code, 0, "output:\n{out}");
    assert!(out.starts_with("ID  "), "output:\n{out}");
    assert!(
        out.lines().next().unwrap().ends_with("USES"),
        "output:\n{out}"
    );
    assert!(
        out.contains("home → address.api, manager → user.api ↺, past[] → address.api, prefs.billing → address.api"),
        "output:\n{out}"
    );
    assert!(
        out.contains("(model not read; see agree run)"),
        "output:\n{out}"
    );
}

#[test]
fn rejects_colliding_sibling_keys_even_in_nested_lists() {
    let dir = project(&[(
        "a.ts",
        "// agree: id=user
interface User {
  firstName: string;
  first_name: number;
  contacts: { zipCode: string;
              zip_code: number }[][];
}
// agree: end\n",
    )]);
    let (out, code) = agree_in(dir.path(), &["run"]);
    assert_ne!(code, 0, "{out}");
    assert!(
        out.contains("a.ts:4: user: first_name and firstName (line 3) normalize to first_name"),
        "{out}"
    );
    assert!(
        out.contains(
            "a.ts:6: user: contacts.zip_code and contacts.zipCode (line 5) normalize to zip_code"
        ),
        "{out}"
    );
}

#[test]
fn strict_fails_on_a_skipped_pair_even_when_another_was_checked() {
    let dir = project(&[
        ("a.py", "# agree: id=db\n# agree: end\n"),
        (
            "a.ts",
            "// agree: id=api\ninterface Api { id: string }\n// agree: end\n// agree: id=ui against=api mode=total\ninterface Ui { id: string }\n// agree: end\n",
        ),
    ]);
    let (out, code) = agree_in(dir.path(), &["run"]);
    assert_eq!(code, 0, "{out}");
    assert!(out.ends_with("Checked 1 pair.\n"), "{out}");
    write_files(
        dir.path(),
        &[(
            "a.py",
            "# agree: id=db against=api mode=total\n# agree: end\n",
        )],
    );
    let (out, code) = agree_in(dir.path(), &["run"]);
    assert_ne!(code, 0, "{out}");
    assert!(out.contains("a.py:1: skipped pair db against api"), "{out}");
}

#[test]
fn ambiguous_target_does_not_generate_secondary_drift() {
    let dir = project(&[(
        "models.ts",
        "// agree: id=api
interface Api { firstName: string; first_name: number }
// agree: end
// agree: id=ui against=api mode=total
interface Ui { firstName: string }
// agree: end\n",
    )]);
    let (out, code) = agree_in(dir.path(), &["run"]);
    assert_ne!(code, 0, "{out}");
    assert!(out.contains("normalize to first_name"), "{out}");
    assert!(out.contains("found 1 problem(s)"), "{out}");
}

#[test]
fn chooses_native_per_block_and_compares_tsx_models() {
    let dir = project(&[(
        "view.tsx",
        "// agree: id=api
interface User { name: string }
// agree: end
// agree: id=ui against=api mode=total grammar=native
type View = { name: string }
// agree: end
",
    )]);
    let (out, code) = agree_in(dir.path(), &["run", "-v"]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("api: User (line 2, grammar=native)"), "{out}");
    assert!(out.contains("ui: View (line 5, grammar=native)"), "{out}");
    assert!(out.ends_with("Checked 1 pair.\n"), "{out}");
}

#[test]
fn invalid_grammar_hints_never_fall_back() {
    for (file, src, expected) in [
        (
            "a.ts",
            "// agree: id=a grammar=typo\ninterface A {}\n// agree: end",
            "unknown grammar",
        ),
        (
            "a.py",
            "# agree: id=a grammar=native\nclass A: pass\n# agree: end",
            "unsupported file type",
        ),
        (
            "a.ts",
            "// agree: id=a grammar=native\nconst A = factory();\n// agree: end",
            "grammar=native cannot read",
        ),
        (
            "a.ts",
            "// agree: id=a grammar=native grammar=native\ninterface A {}\n// agree: end",
            "duplicate key",
        ),
    ] {
        let dir = project(&[(file, src), ("agree.toml", "[check]\nstrict = false\n")]);
        let (out, code) = agree_in(dir.path(), &["run"]);
        assert_ne!(code, 0, "{out}");
        assert!(
            out.contains(&format!("{file}:1:")) && out.contains(expected),
            "{out}"
        );
    }
}

#[test]
fn zod_checks_mixed_models_and_catches_a_real_mutation() {
    let src = r#"import { z as schema } from "zod";
// agree: id=user.api
export const User = schema.strictObject({
  id: schema.int().positive(),
  email: schema.email(),
  profile: schema.object({ tags: schema.array(schema.string()) }).nullish(),
});
// agree: end
// agree: id=user.ui against=user.api mode=total
interface View { id: number; email: string; profile?: { tags: string[] } | null }
// agree: end
"#;
    let dir = project(&[("user.ts", src)]);
    let (out, code) = agree_in(dir.path(), &["run", "-v"]);
    assert_eq!(code, 0, "{out}");
    assert!(
        out.contains("user.api: User (line 3, grammar=zod)"),
        "{out}"
    );
    assert!(
        out.contains("user.ui: View (line 10, grammar=native)"),
        "{out}"
    );
    assert!(out.ends_with("Checked 1 pair.\n"), "{out}");
    write_files(
        dir.path(),
        &[(
            "user.ts",
            &src.replace("schema.string()", "schema.boolean()"),
        )],
    );
    let (out, code) = agree_in(dir.path(), &["run"]);
    assert_ne!(code, 0, "{out}");
    assert!(
        out.contains("profile.tags: string here, but boolean"),
        "{out}"
    );
}

#[test]
fn zod_explicit_hint_requires_a_real_import() {
    for source in ["zod/v4", "./local", "zod/v3"] {
        let src = format!(
            "import * as z from '{source}';\n// agree: id=a grammar=zod\nconst A = z.looseObject({{ok: z.boolean()}});\n// agree: end\n"
        );
        let dir = project(&[("a.tsx", &src)]);
        let (out, code) = agree_in(dir.path(), &["run", "-v"]);
        if source == "zod/v4" {
            assert_eq!(code, 0, "{out}");
            assert!(out.contains("ok: boolean"), "{out}");
        } else {
            assert_ne!(code, 0, "{out}");
            assert!(out.contains("grammar=zod cannot read"), "{out}");
        }
    }
}

#[test]
fn zod_never_silently_drops_unsupported_members() {
    for expr in [
        "...other",
        "value: z.string().transform(f)",
        "value: z.number().nullable().array()",
        "value: z.coerce.number()",
        "[key]: z.string()",
    ] {
        let src = format!(
            "import {{ z }} from 'zod';\n// agree: id=a\nconst A = z.object({{ {expr} }});\n// agree: end\n"
        );
        let dir = project(&[("a.ts", &src)]);
        let (out, code) = agree_in(dir.path(), &["run"]);
        assert_ne!(code, 0, "{out}");
        assert!(out.contains("a.ts:3: unsupported Zod"), "{out}");
    }
}

#[test]
fn zod_references_resolve_in_the_shared_index() {
    let dir = project(&[(
        "models.ts",
        r#"import { z } from "zod";
// agree: id=address.api
const AddressSchema = z.object({ zip: z.string() });
// agree: end
// agree: id=user.api
const UserSchema = z.object({ address: AddressSchema });
// agree: end
// agree: id=user.ui against=user.api mode=total
interface User { address: { zip: string } }
// agree: end"#,
    )]);
    let (out, code) = agree_in(dir.path(), &["run", "-v"]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("address: → address.api"), "{out}");
    assert!(out.ends_with("Checked 1 pair.\n"), "{out}");
}
