//! Which lattice cells make up the solid block, and what colour each one is
//! (port of `structure.js`). The InstancedMesh itself is still built in JS.

use std::collections::HashSet;

use crate::config::{colors, Block};
use crate::lattice::{cavity_profile, Cell};

#[derive(Clone, Copy, Debug)]
pub struct StructureNode {
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub is_cut_edge: bool,
    pub color: u32,
}

impl StructureNode {
    pub fn cell(&self) -> Cell {
        (self.x, self.y, self.z)
    }
}

fn is_adjacent_to_cavity(c: Cell, cavity: &HashSet<Cell>) -> bool {
    for dz in -1..=1 {
        for dy in -1..=1 {
            for dx in -1..=1 {
                if cavity.contains(&(c.0 + dx, c.1 + dy, c.2 + dz)) {
                    return true;
                }
            }
        }
    }
    false
}

fn color_for(block: &Block, c: Cell, is_cut_edge: bool, cavity: &HashSet<Cell>) -> u32 {
    let mut color = colors::STRUCTURE;
    if is_adjacent_to_cavity(c, cavity) {
        color = colors::WALL;
    }
    if c.1 >= block.height - 2 {
        color = colors::TOP;
    }
    if is_cut_edge {
        color = colors::CUT_EDGE;
    }
    color
}

/// Solid nodes in the same order the JS version produced them, so the
/// InstancedMesh `instanceId` maps 1:1 onto this Vec's index.
pub fn collect_solid_nodes(block: &Block, cavity: &HashSet<Cell>) -> Vec<StructureNode> {
    let mut nodes = Vec::new();
    for z in 0..block.depth {
        let p = cavity_profile(block, z);
        for y in 0..block.height {
            for x in 0..block.width {
                if cavity.contains(&(x, y, z)) {
                    continue;
                }
                let dx = (x as f64 - p.center_x).abs();
                let above_center = (y as f64) > p.center_y;
                if above_center && dx < p.radius + 0.5 {
                    continue; // the open shaft above the tunnel
                }
                let is_cut_edge = above_center && dx >= p.radius + 0.5 && dx <= p.radius + 1.5;
                let color = color_for(block, (x, y, z), is_cut_edge, cavity);
                nodes.push(StructureNode { x, y, z, is_cut_edge, color });
            }
        }
    }
    nodes
}
