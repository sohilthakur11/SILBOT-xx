//! Exterior awareness (Definition 4.2). The paper gives particles the ability
//! to tell a hole node (`in`) from an exterior node (`out`) by local sensing;
//! the simulator provides that sense with a global flood fill. Particles only
//! ever read the labels of nodes inside their own 2-hop view.

use std::collections::{HashSet, VecDeque};

use super::lattice::{neighbors, Hex};

/// Which nodes bound a hole. (Open interpretation point.)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Walls {
    /// Any node holding a particle (contracted or expanded) bounds a hole.
    Occupied,
    /// Only contracted particles bound a hole; an expanded particle's node
    /// lets the hole "leak" to the exterior.
    Contracted,
}

impl Walls {
    pub fn parse(s: &str) -> Option<Walls> {
        match s.to_ascii_lowercase().as_str() {
            "occupied" => Some(Walls::Occupied),
            "contracted" => Some(Walls::Contracted),
            _ => None,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Walls::Occupied => "occupied",
            Walls::Contracted => "contracted",
        }
    }
}

/// Returns the set of `in` nodes: empty nodes not reachable from the exterior.
/// `is_wall(h)` says whether a node blocks the flood; `is_empty(h)` whether it
/// holds no particle. Every node outside the bounding box is exterior.
pub fn hole_nodes(
    occupied: impl Iterator<Item = Hex> + Clone,
    is_wall: impl Fn(Hex) -> bool,
    is_empty: impl Fn(Hex) -> bool,
) -> HashSet<Hex> {
    let mut it = occupied.clone().peekable();
    if it.peek().is_none() {
        return HashSet::new();
    }
    let (mut q0, mut q1, mut r0, mut r1) = (i32::MAX, i32::MIN, i32::MAX, i32::MIN);
    for (q, r) in occupied {
        q0 = q0.min(q);
        q1 = q1.max(q);
        r0 = r0.min(r);
        r1 = r1.max(r);
    }
    // one-node margin so the border ring is guaranteed exterior
    let (q0, q1, r0, r1) = (q0 - 1, q1 + 1, r0 - 1, r1 + 1);
    let inside = |h: Hex| h.0 >= q0 && h.0 <= q1 && h.1 >= r0 && h.1 <= r1;

    let mut outside: HashSet<Hex> = HashSet::new();
    let mut queue: VecDeque<Hex> = VecDeque::new();
    for q in q0..=q1 {
        for r in r0..=r1 {
            let border = q == q0 || q == q1 || r == r0 || r == r1;
            if border && !is_wall((q, r)) {
                outside.insert((q, r));
                queue.push_back((q, r));
            }
        }
    }
    while let Some(h) = queue.pop_front() {
        for n in neighbors(h) {
            if inside(n) && !is_wall(n) && outside.insert(n) {
                queue.push_back(n);
            }
        }
    }

    let mut holes = HashSet::new();
    for q in q0..=q1 {
        for r in r0..=r1 {
            let h = (q, r);
            if is_empty(h) && !outside.contains(&h) {
                holes.insert(h);
            }
        }
    }
    holes
}
