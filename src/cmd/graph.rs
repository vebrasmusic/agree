//! `agree graph`: show how blocks are checked against each other.

use std::collections::HashMap;
use std::io::{self, Write};

use clap::ValueEnum;

use crate::cmd::run::{load_project, read_models};
use crate::index::Index;
use crate::schema::{Field, Kind, Type};
use crate::tree::{Node, trees};

/// For each block id, the lines shown under it with --verbose.
type Details = HashMap<String, Vec<String>>;

/// Output format for `agree graph`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ValueEnum)]
pub enum Mode {
    /// A tree per root block
    #[default]
    Graph,
    /// One row per block
    Table,
}

/// Prints the project's block trees in the given mode. Refuses to draw a
/// project with lint problems, printing them instead. With verbose, also
/// reads each block's model and shows which other models its fields use.
/// Problems reading models are left for `agree run` to report.
pub fn graph(out: &mut impl Write, mode: Mode, verbose: bool) -> anyhow::Result<()> {
    let project = load_project(out)?;
    if project.blocks.is_empty() {
        writeln!(out, "No agree blocks found.")?;
        return Ok(());
    }
    let (blocks, details) = if verbose {
        let index = read_models(&project.config, project.blocks)?.index;
        let details = details(&index);
        (index.blocks, details)
    } else {
        (project.blocks, Details::new())
    };
    let trees = trees(&blocks);
    match mode {
        Mode::Graph => render_graph(out, &trees, &details)?,
        Mode::Table => render_table(out, &trees, &details)?,
    }
    Ok(())
}

/// For each block, a line per field that uses another model, such as
/// "· address → address.api", or a note that its model wasn't read.
fn details(index: &Index) -> Details {
    let mut details = Details::new();
    for block in &index.blocks {
        let id = &block.id;
        let lines = match index.shape(id) {
            Some(shape) => {
                let mut lines = Vec::new();
                let Kind::Object(fields) = &shape.kind;
                add_refs(&shape.id, fields, "", &mut lines);
                lines
            }
            None => vec!["· (model not read; see agree run)".to_string()],
        };
        details.insert(id.to_string(), lines);
    }
    details
}

/// Adds a line for each field that refers to a model, with its path:
/// dotted into inline objects, with [] for lists.
fn add_refs(shape_id: &str, fields: &[Field], path: &str, lines: &mut Vec<String>) {
    fn walk(shape_id: &str, ty: &Type, path: &str, lines: &mut Vec<String>) {
        match ty {
            Type::Ref(id) => {
                let self_ref = if id == shape_id { " ↺" } else { "" };
                lines.push(format!("· {path} → {id}{self_ref}"));
            }
            Type::List(element) => walk(shape_id, element, &format!("{path}[]"), lines),
            Type::Inline(Kind::Object(fields)) => add_refs(shape_id, fields, path, lines),
            _ => {}
        }
    }
    for field in fields {
        let path = if path.is_empty() {
            field.name.clone()
        } else {
            format!("{path}.{}", field.name)
        };
        walk(shape_id, &field.ty, &path, lines);
    }
}

/// Prints one row per block, in tree order. With details, adds a USES
/// column listing them.
fn render_table(out: &mut impl Write, trees: &[Node], details: &Details) -> io::Result<()> {
    let mut header = vec!["ID", "AGAINST", "MODE", "LOCATION"];
    if !details.is_empty() {
        header.push("USES");
    }
    let mut rows = vec![header.into_iter().map(String::from).collect()];
    for tree in trees {
        add_table_rows(tree, details, &mut rows);
    }
    write_columns(out, &[rows])
}

/// Adds a table row for node, then for each of its descendants.
fn add_table_rows(node: &Node, details: &Details, rows: &mut Vec<Vec<String>>) {
    let b = &node.block;
    let mut row = vec![
        b.id.clone(),
        b.against.clone().unwrap_or("-".to_string()),
        b.mode.map_or("-", |m| m.as_str()).to_string(),
        format!("{}:{}-{}", b.file, b.start, b.end),
    ];
    if let Some(lines) = details.get(&b.id) {
        let uses: Vec<&str> = lines.iter().map(|l| l.trim_start_matches("· ")).collect();
        row.push(if uses.is_empty() {
            "-".to_string()
        } else {
            uses.join(", ")
        });
    }
    rows.push(row);
    for child in &node.children {
        add_table_rows(child, details, rows);
    }
}

/// Prints each tree with box-drawing branches, then the mode and location of
/// each block in columns aligned across all trees:
///
/// ```text
/// banana.db                   backend/models.py:1
/// ├── banana.admin   partial  admin/forms.py:1
/// └── banana.api     total    backend/schemas.py:2
///     └── banana.ui  partial  web/banana.ts:1
/// ```
///
/// Trees are separated by blank lines. Roots with nothing checked against
/// them are printed together as one final group. Each block's details, if
/// any, are drawn under it:
///
/// ```text
/// user.api     total    api/schemas.ts:9
/// │   · address → address.api
/// └── user.ui  partial  web/user.ts:1
/// ```
pub fn render_graph(out: &mut impl Write, trees: &[Node], details: &Details) -> io::Result<()> {
    let mut groups = Vec::new();
    let mut lone_roots = Vec::new();
    for tree in trees {
        if tree.children.is_empty() {
            add_graph_rows(tree, "", "", details, &mut lone_roots);
        } else {
            let mut rows = Vec::new();
            add_graph_rows(tree, "", "", details, &mut rows);
            groups.push(rows);
        }
    }
    if !lone_roots.is_empty() {
        groups.push(lone_roots);
    }
    write_columns(out, &groups)
}

/// Adds a graph row for node, then for each of its descendants. `branch` is
/// drawn before node's id, and `indent` before its children's branches.
fn add_graph_rows(
    node: &Node,
    branch: &str,
    indent: &str,
    details: &Details,
    rows: &mut Vec<Vec<String>>,
) {
    let b = &node.block;
    rows.push(vec![
        format!("{branch}{}", b.id),
        b.mode.map_or("", |m| m.as_str()).to_string(),
        format!("{}:{}", b.file, b.start),
    ]);
    // Details hang under the block, inside the guide to its children.
    let guide = if node.children.is_empty() {
        "    "
    } else {
        "│   "
    };
    for line in details.get(&b.id).into_iter().flatten() {
        rows.push(vec![format!("{indent}{guide}{line}")]);
    }
    for (i, child) in node.children.iter().enumerate() {
        let is_last = i == node.children.len() - 1;
        let (child_branch, child_indent) = if is_last {
            ("└── ", "    ")
        } else {
            ("├── ", "│   ")
        };
        add_graph_rows(
            child,
            &format!("{indent}{child_branch}"),
            &format!("{indent}{child_indent}"),
            details,
            rows,
        );
    }
}

/// Prints groups of rows separated by blank lines, padding every column but
/// the last to its widest entry across all groups (plus a gap of two). A
/// column that's empty on every row is dropped. A row with a single cell is
/// printed as it is, and doesn't widen the first column.
fn write_columns(out: &mut impl Write, groups: &[Vec<Vec<String>>]) -> io::Result<()> {
    let columns = groups.iter().flatten().map(Vec::len).max().unwrap_or(0);
    if columns == 0 {
        return Ok(());
    }
    let mut widths = vec![0; columns];
    for row in groups.iter().flatten().filter(|r| r.len() == columns) {
        for (col, cell) in row.iter().enumerate() {
            widths[col] = widths[col].max(cell.chars().count());
        }
    }
    let last_col = widths.len() - 1;

    for (i, group) in groups.iter().enumerate() {
        if i > 0 {
            writeln!(out)?;
        }
        for row in group {
            if row.len() == 1 && columns > 1 {
                writeln!(out, "{}", row[0])?;
                continue;
            }
            let mut line = String::new();
            for (col, cell) in row.iter().enumerate() {
                if col == last_col {
                    line.push_str(cell);
                } else if widths[col] > 0 {
                    line.push_str(&format!("{cell:<width$}  ", width = widths[col]));
                }
            }
            writeln!(out, "{line}")?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
