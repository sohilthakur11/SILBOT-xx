//! Lattice geometry and cavity shape (port of `lattice.js`).

use std::collections::HashSet;

use crate::config::{lattice::*, Block};

/// A lattice cell in grid coordinates (x, y, z).
pub type Cell = (i32, i32, i32);

/// Grid coordinates -> world-space position used by three.js.
pub fn grid_to_world(x: i32, y: i32, z: i32) -> [f64; 3] {
    let mut wx = x as f64 * DX;
    let mut wy = y as f64 * DY;
    let wz = z as f64 * DZ;
    if y % 2 != 0 {
        wx += OFFSET_Y;
    }
    if z % 2 != 0 {
        wx += OFFSET_Z_X;
        wy += OFFSET_Z_Y;
    }
    [wx, wy, wz]
}

pub fn cell_to_world(c: Cell) -> [f64; 3] {
    grid_to_world(c.0, c.1, c.2)
}

pub fn ease_in_out_cubic(t: f64) -> f64 {
    if t < 0.5 {
        4.0 * t * t * t
    } else {
        1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
    }
}

/// Cross-section of the winding tunnel at depth `z`.
#[derive(Clone, Copy, Debug)]
pub struct CavityProfile {
    pub center_x: f64,
    pub center_y: f64,
    pub radius: f64,
}

pub fn cavity_profile(block: &Block, z: i32) -> CavityProfile {
    let z = z as f64;
    CavityProfile {
        center_x: block.width as f64 / 2.0 + (z * 0.25).sin() * 1.5,
        center_y: block.height as f64 / 2.0 + (z * 0.2).cos() * 1.0,
        radius: 2.2 + (z * 0.4).sin() * 0.6,
    }
}

pub fn is_cavity(block: &Block, x: i32, y: i32, z: i32) -> bool {
    if x <= 1 || x >= block.width - 2 || y <= 1 {
        return false;
    }
    let p = cavity_profile(block, z);
    let dx = (x as f64 - p.center_x).abs();
    let dy = y as f64 - p.center_y;
    let in_sphere = (dx * dx + dy * dy).sqrt() < p.radius;
    let in_shaft = (y as f64) > p.center_y && dx < p.radius + 0.5 && y < block.height;
    in_sphere || in_shaft
}

/// All cavity cells, plus the cells on the z = 0 face sorted by x.
pub fn build_cavity_map(block: &Block) -> (HashSet<Cell>, Vec<Cell>) {
    let mut cavity = HashSet::new();
    let mut entry_nodes = Vec::new();
    for z in 0..block.depth {
        for y in 0..block.height {
            for x in 0..block.width {
                if !is_cavity(block, x, y, z) {
                    continue;
                }
                cavity.insert((x, y, z));
                if z == 0 {
                    entry_nodes.push((x, y, z));
                }
            }
        }
    }
    entry_nodes.sort_by_key(|c| c.0);
    (cavity, entry_nodes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{BLOCK_BIG, BLOCK_SMALL};

    #[test]
    fn grid_to_world_matches_js_offsets() {
        assert_eq!(grid_to_world(0, 0, 0), [0.0, 0.0, 0.0]);
        // odd y shifts x by half a cell
        let p = grid_to_world(2, 1, 0);
        assert!((p[0] - 2.5).abs() < 1e-12 && (p[1] - DY).abs() < 1e-12);
        // odd z shifts x and y
        let p = grid_to_world(0, 0, 1);
        assert!((p[0] - 0.5).abs() < 1e-12);
        assert!((p[1] - OFFSET_Z_Y).abs() < 1e-12);
        assert!((p[2] - DZ).abs() < 1e-12);
        // negative odd coordinates behave like JS (`-1 % 2 !== 0`)
        let p = grid_to_world(0, -1, 0);
        assert!((p[0] - 0.5).abs() < 1e-12);
    }

    #[test]
    fn easing_endpoints() {
        assert_eq!(ease_in_out_cubic(0.0), 0.0);
        assert_eq!(ease_in_out_cubic(1.0), 1.0);
        assert!((ease_in_out_cubic(0.5) - 0.5).abs() < 1e-12);
    }

    #[test]
    fn cavities_are_non_empty_and_inside_block() {
        for b in [BLOCK_BIG, BLOCK_SMALL] {
            let (cav, entry) = build_cavity_map(&b);
            assert!(!cav.is_empty());
            assert!(!entry.is_empty());
            for &(x, y, z) in &cav {
                assert!(x > 1 && x < b.width - 2 && y > 1 && y < b.height && z >= 0 && z < b.depth);
            }
        }
    }
}
