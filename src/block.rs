//! Finds and validates agree blocks in source files.
//!
//! A block is delimited by two comment lines:
//!
//! ```text
//! # agree: id=banana.api against=banana.db mode=total
//! ...
//! # agree: end
//! ```
//!
//! Any comment starting with "agree:" is a marker. The opening one takes
//! key=value arguments in any order. `id` is required; `against` and `mode`
//! must appear together and mark the block as checked against another block.
//! Optional `grammar=native` selects the native reader for just this block.
//! Any common comment prefix works: `#`, `//`, `--`,
//! `/* */` and `<!-- -->`.

use std::collections::HashMap;
use std::fmt;

/// How a block is checked against the block it names in `against`: which
/// fields must exist on each side. Fields both blocks have must always
/// match.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Both blocks have the same fields.
    Total,
    /// Every field of this block exists in the other; the other can have
    /// more.
    Subset,
    /// Every field of the other block exists in this one; this one can have
    /// more.
    Superset,
    /// Neither block needs the other's fields.
    Partial,
}

impl Mode {
    /// Every mode, in the order they're listed in messages.
    pub const ALL: [Mode; 4] = [Mode::Total, Mode::Subset, Mode::Superset, Mode::Partial];

    /// The name used for the mode in markers and output.
    pub fn as_str(self) -> &'static str {
        match self {
            Mode::Total => "total",
            Mode::Subset => "subset",
            Mode::Superset => "superset",
            Mode::Partial => "partial",
        }
    }
}

/// One region delimited by an "agree: id=..." comment and an "agree: end" one.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Block {
    pub file: String,
    /// Line of the opening "agree: id=..." marker, 1-based.
    pub start: usize,
    /// Line of the "agree: end" marker, 1-based.
    pub end: usize,
    pub id: String,
    /// Optional model reader requested by grammar= on this block.
    pub grammar: Option<String>,
    /// Id of the block this one is checked against; None for a root.
    pub against: Option<String>,
    /// How this block is checked against `against`; None for a root.
    pub mode: Option<Mode>,
    /// Fields, on either side, that the check against `against` skips,
    /// from ignore=a,b. Nested fields are written with dots: address.zip.
    pub ignore: Vec<String>,
    /// Text between the markers.
    pub body: String,
}

/// A lint error tied to a location.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Problem {
    pub file: String,
    pub line: usize,
    pub msg: String,
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}: {}", self.file, self.line, self.msg)
    }
}

/// Whether s is a block id: dot-separated segments of letters, digits, `_`
/// and `-`, such as "banana" or "banana.api".
pub fn is_id(s: &str) -> bool {
    !s.is_empty()
        && s.split('.').all(|seg| {
            !seg.is_empty()
                && seg
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        })
}

/// Comment openers agree recognizes, in any language.
pub const COMMENT_PREFIXES: [&str; 5] = ["<!--", "//", "/*", "#", "--"];
/// Comment closers stripped from the end of a marker.
pub const COMMENT_SUFFIXES: [&str; 2] = ["-->", "*/"];

#[derive(Debug, PartialEq)]
enum Marker<'a> {
    Start(Vec<&'a str>),
    End(Vec<&'a str>),
}

/// Returns the agree marker on line, if there is one, and whether it's
/// missing its colon. "# agree id=a" and "# agree end" are read as the
/// markers they were meant to be, so the typo is the only problem reported.
fn marker(line: &str) -> Option<(Marker<'_>, bool)> {
    let s = line.trim();
    let mut s = COMMENT_PREFIXES
        .iter()
        .find_map(|p| s.strip_prefix(p))?
        .trim();
    for suffix in COMMENT_SUFFIXES {
        s = s.strip_suffix(suffix).unwrap_or(s);
    }
    let (args, missing_colon) = match s.strip_prefix("agree:") {
        Some(rest) => (rest, false),
        None => (s.strip_prefix("agree ")?, true),
    };
    let args: Vec<&str> = args.split_whitespace().collect();
    let marker = match args.first() {
        Some(&"end") => Marker::End(args[1..].to_vec()),
        // Without the colon, only something that looks like a marker counts,
        // so prose such as "# agree with this" is left alone.
        Some(first) if missing_colon && !first.contains('=') => return None,
        None if missing_colon => return None,
        _ => Marker::Start(args),
    };
    Some((marker, missing_colon))
}

/// Finds the blocks in one file and reports problems with its markers.
/// Blocks whose start marker has a valid id are returned even if the marker
/// has other problems, so that they don't cause knock-on errors in lint.
pub fn parse(file: &str, src: &str) -> (Vec<Block>, Vec<Problem>) {
    let mut blocks = Vec::new();
    let mut problems = Vec::new();
    let mut open: Option<Block> = None; // block whose end hasn't been seen
    let report = |problems: &mut Vec<Problem>, line: usize, msg: String| {
        problems.push(Problem {
            file: file.into(),
            line,
            msg,
        });
    };
    let unclosed = r#"block has no matching "agree: end""#;

    for (i, line) in src.split_inclusive('\n').enumerate() {
        let n = i + 1;
        let found = marker(line);
        if let Some((_, true)) = found {
            report(
                &mut problems,
                n,
                r#"missing colon; write "agree: id=..." and "agree: end""#.into(),
            );
        }
        match found.map(|(marker, _)| marker) {
            None => {
                if let Some(b) = &mut open {
                    b.body.push_str(line);
                }
            }
            Some(Marker::Start(args)) => {
                if let Some(b) = &open {
                    report(&mut problems, b.start, unclosed.into());
                }
                let (b, arg_problems) = parse_start(file, n, &args);
                problems.extend(arg_problems);
                open = Some(b);
            }
            Some(Marker::End(args)) => {
                if !args.is_empty() {
                    report(
                        &mut problems,
                        n,
                        r#""agree: end" takes no arguments"#.into(),
                    );
                }
                match open.take() {
                    None => report(
                        &mut problems,
                        n,
                        r#""agree: end" without an opening "agree: id=...""#.into(),
                    ),
                    Some(mut b) => {
                        b.end = n;
                        if is_id(&b.id) {
                            blocks.push(b);
                        }
                    }
                }
            }
        }
    }
    if let Some(b) = &open {
        report(&mut problems, b.start, unclosed.into());
    }
    (blocks, problems)
}

/// Builds a block from the arguments of a start marker on line n.
fn parse_start(file: &str, n: usize, args: &[&str]) -> (Block, Vec<Problem>) {
    let mut b = Block {
        file: file.into(),
        start: n,
        ..Block::default()
    };
    let mut problems = Vec::new();
    let mut report = |msg: String| {
        problems.push(Problem {
            file: file.into(),
            line: n,
            msg,
        })
    };

    let mut seen = std::collections::HashSet::new();
    let mut mode = ""; // checked once we know whether there's an against
    for arg in args {
        let (key, value) = arg.split_once('=').unwrap_or((arg, ""));
        if key.is_empty() || value.is_empty() {
            report(format!("malformed argument {arg:?}; expected key=value"));
            if !key.is_empty() {
                seen.insert(key); // "id=" shouldn't also report a missing id
            }
            continue;
        }
        if !seen.insert(key) {
            report(format!("duplicate key {key:?}"));
            continue;
        }
        match key {
            "id" => b.id = value.into(),
            "grammar" => b.grammar = Some(value.into()),
            "against" => b.against = Some(value.into()),
            "mode" => mode = value,
            "ignore" => {
                for name in value.split(',') {
                    if name.is_empty() || name.split('.').any(str::is_empty) {
                        report(format!(
                            "malformed ignore {value:?}; expected field names separated by commas"
                        ));
                        break;
                    }
                    if b.ignore.iter().any(|n| n == name) {
                        report(format!("ignore lists {name:?} twice"));
                    } else {
                        b.ignore.push(name.to_string());
                    }
                }
            }
            _ => report(format!(
                "unknown key {key:?}; expected id, against, mode, grammar or ignore"
            )),
        }
    }

    if !seen.contains("id") {
        report(r#"missing required key "id""#.into());
    } else if !b.id.is_empty() && !is_id(&b.id) {
        report(format!(
            "invalid id {:?}; use letters, digits, _ and -, optionally namespaced with dots",
            b.id
        ));
    }
    if let Some(against) = &b.against {
        if !is_id(against) {
            report(format!(
                "invalid against {against:?}; it must be a block id"
            ));
        } else if *against == b.id {
            report(format!("block {:?} cannot be checked against itself", b.id));
        }
    }
    let modes: Vec<&str> = Mode::ALL.iter().map(|m| m.as_str()).collect();
    let modes = modes.join(", ");
    let (has_against, has_mode) = (seen.contains("against"), seen.contains("mode"));
    if has_against && !has_mode {
        report(format!(
            r#"missing required key "mode" ({modes}) for a block with "against""#
        ));
    } else if has_mode && !has_against {
        report(r#""mode" requires "against"; a block without "against" is a root"#.into());
    } else if has_mode {
        match Mode::ALL.iter().find(|m| m.as_str() == mode) {
            Some(m) => b.mode = Some(*m),
            None => report(format!("unknown mode {mode:?}; expected one of {modes}")),
        }
    }
    if seen.contains("ignore") && !has_against {
        report(r#""ignore" requires "against"; a root isn't checked against anything"#.into());
    }
    (b, problems)
}

/// Reports problems that span blocks, such as duplicate ids and cycles.
pub fn lint(blocks: &[Block]) -> Vec<Problem> {
    let mut problems = Vec::new();
    let mut by_id: HashMap<&str, &Block> = HashMap::new();
    for b in blocks {
        match by_id.get(b.id.as_str()) {
            Some(prev) => problems.push(Problem {
                file: b.file.clone(),
                line: b.start,
                msg: format!(
                    "duplicate id {:?} (first defined at {}:{})",
                    b.id, prev.file, prev.start
                ),
            }),
            None => {
                by_id.insert(&b.id, b);
            }
        }
    }
    for b in blocks {
        if let Some(against) = &b.against
            && !by_id.contains_key(against.as_str())
        {
            problems.push(Problem {
                file: b.file.clone(),
                line: b.start,
                msg: format!("against {against:?} does not match any block id"),
            });
        }
    }
    problems.extend(cycles(blocks, &by_id));
    problems
}

/// Reports each loop of against references once. Every block has at most one
/// parent, so following against from any block reaches a root, an unknown id,
/// or a block already seen.
fn cycles(blocks: &[Block], by_id: &HashMap<&str, &Block>) -> Vec<Problem> {
    #[derive(Clone, Copy, PartialEq)]
    enum State {
        Visiting, // on the path currently being followed
        Done,
    }
    let mut state: HashMap<&str, State> = HashMap::new();
    let mut problems = Vec::new();
    for b in blocks {
        let mut path: Vec<&str> = Vec::new();
        let mut next = Some(b.id.as_str());
        while let Some(id) = next {
            if state.contains_key(id) {
                break;
            }
            let Some(cur) = by_id.get(id) else {
                break; // unknown id, already reported
            };
            state.insert(id, State::Visiting);
            path.push(id);
            next = cur.against.as_deref();
        }
        if let Some(id) = next
            && state.get(id) == Some(&State::Visiting)
        {
            let start = path.iter().position(|p| *p == id).unwrap();
            problems.push(cycle_problem(&path[start..], by_id));
        }
        for id in path {
            state.insert(id, State::Done);
        }
    }
    problems
}

/// Reports a loop at its earliest block (by file, then line), listed from
/// that block.
fn cycle_problem(cycle: &[&str], by_id: &HashMap<&str, &Block>) -> Problem {
    let key = |id: &&str| {
        let b = by_id[id];
        (b.file.as_str(), b.start)
    };
    let start = (0..cycle.len()).min_by_key(|&i| key(&cycle[i])).unwrap();
    let ids: Vec<&str> = cycle[start..]
        .iter()
        .chain(&cycle[..=start])
        .copied()
        .collect();
    let first = by_id[ids[0]];
    Problem {
        file: first.file.clone(),
        line: first.start,
        msg: format!("against forms a cycle: {}", ids.join(" -> ")),
    }
}

#[cfg(test)]
mod tests;
