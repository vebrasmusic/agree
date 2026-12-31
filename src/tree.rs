//! Arranges blocks into the trees formed by their against references.

use std::collections::HashMap;

use crate::block::Block;

/// A block and the blocks checked against it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Node {
    pub block: Block,
    pub children: Vec<Node>,
}

/// Arranges blocks into trees rooted at blocks without against. Roots and
/// siblings are sorted by id, except that roots with nothing checked against
/// them come last. Assumes lint found no problems, so every against names
/// exactly one block and there are no cycles.
pub fn trees(blocks: &[Block]) -> Vec<Node> {
    let mut children: HashMap<&str, Vec<&Block>> = HashMap::new();
    let mut roots = Vec::new();
    for b in blocks {
        match &b.against {
            None => roots.push(b),
            Some(against) => children.entry(against.as_str()).or_default().push(b),
        }
    }
    let mut trees: Vec<Node> = roots.into_iter().map(|b| build(b, &children)).collect();
    trees.sort_by(|a, b| {
        (a.children.is_empty(), &a.block.id).cmp(&(b.children.is_empty(), &b.block.id))
    });
    trees
}

fn build(b: &Block, children: &HashMap<&str, Vec<&Block>>) -> Node {
    let mut kids: Vec<Node> = children
        .get(b.id.as_str())
        .into_iter()
        .flatten()
        .map(|c| build(c, children))
        .collect();
    kids.sort_by(|x, y| x.block.id.cmp(&y.block.id));
    Node {
        block: b.clone(),
        children: kids,
    }
}

#[cfg(test)]
mod tests;
