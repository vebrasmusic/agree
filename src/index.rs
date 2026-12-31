//! The project's blocks and models, with lookup tables built once so that
//! finding a block, a model or its neighbours doesn't mean searching every
//! one of them.
//!
//! The tables hold positions in `blocks` and `shapes`. Resolving types
//! changes only the fields inside shapes, never their ids, names or files,
//! so the tables stay valid while it runs.

use std::collections::HashMap;

use crate::block::Block;
use crate::schema::Shape;

pub struct Index {
    /// Every block, in scan order.
    pub blocks: Vec<Block>,
    /// One per block whose model could be read.
    pub shapes: Vec<Shape>,
    block_by_id: HashMap<String, usize>,
    shape_by_id: HashMap<String, usize>,
    /// Model name, such as "Address", to every shape declaring it.
    shapes_by_name: HashMap<String, Vec<usize>>,
    /// File to its shapes, in the order they were read.
    shapes_by_file: HashMap<String, Vec<usize>>,
}

impl Index {
    pub fn new(blocks: Vec<Block>, shapes: Vec<Shape>) -> Index {
        let mut index = Index {
            block_by_id: HashMap::with_capacity(blocks.len()),
            shape_by_id: HashMap::with_capacity(shapes.len()),
            shapes_by_name: HashMap::new(),
            shapes_by_file: HashMap::new(),
            blocks,
            shapes,
        };
        for (i, b) in index.blocks.iter().enumerate() {
            // lint rejects duplicate ids before an index is built; keep the
            // first if one slips through.
            index.block_by_id.entry(b.id.clone()).or_insert(i);
        }
        for (i, s) in index.shapes.iter().enumerate() {
            index.shape_by_id.entry(s.id.clone()).or_insert(i);
            index
                .shapes_by_name
                .entry(s.name.clone())
                .or_default()
                .push(i);
            index
                .shapes_by_file
                .entry(s.file.clone())
                .or_default()
                .push(i);
        }
        index
    }

    pub fn block(&self, id: &str) -> Option<&Block> {
        self.block_by_id.get(id).map(|&i| &self.blocks[i])
    }

    pub fn shape(&self, id: &str) -> Option<&Shape> {
        self.shape_by_id.get(id).map(|&i| &self.shapes[i])
    }

    /// The shapes declaring a model called name, in any language.
    pub fn named(&self, name: &str) -> impl Iterator<Item = &Shape> {
        let positions = self.shapes_by_name.get(name).map_or(&[][..], Vec::as_slice);
        positions.iter().map(|&i| &self.shapes[i])
    }

    /// The shapes read from file, in order.
    pub fn in_file(&self, file: &str) -> impl Iterator<Item = &Shape> {
        let positions = self.shapes_by_file.get(file).map_or(&[][..], Vec::as_slice);
        positions.iter().map(|&i| &self.shapes[i])
    }

    /// Whether blocks a and b are the same block or one is checked against
    /// the other, so that their own pair compares their fields.
    pub fn linked(&self, a: &str, b: &str) -> bool {
        let against = |id: &str| self.block(id).and_then(|blk| blk.against.as_deref());
        a == b || against(a) == Some(b) || against(b) == Some(a)
    }
}

#[cfg(test)]
mod tests;
