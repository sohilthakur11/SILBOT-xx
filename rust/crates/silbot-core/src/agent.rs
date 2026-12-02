//! A single SILBOT particle: its movement state machine and the stretch /
//! squeeze pose used for rendering (port of `agent.js`).
//!
//! The agent never touches the occupancy map itself; the Simulator tells it
//! whether its target is blocked and applies the map update when it arrives.

use crate::config::{AGENT_SPEED, BLOCKED_TOUCH_FRACTION};
use crate::lattice::{cell_to_world, ease_in_out_cubic, Cell};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AgentState {
    Contracted,
    Expanding,
    Waiting,
    FinishingExpansion,
    Contracting,
    Solidified,
}

/// Transform handed to three.js: the group's position + rotation, and the
/// inner mesh's scale (exactly how the JS version split it).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub position: [f64; 3],
    pub quaternion: [f64; 4], // x, y, z, w
    pub scale: [f64; 3],
}

impl Pose {
    pub const FLOATS: usize = 10;

    pub fn write_to(&self, out: &mut Vec<f32>) {
        out.extend(self.position.iter().map(|&v| v as f32));
        out.extend(self.quaternion.iter().map(|&v| v as f32));
        out.extend(self.scale.iter().map(|&v| v as f32));
    }
}

#[derive(Clone, Debug)]
pub struct Agent {
    pub id: u32,
    pub color: u32,
    pub pos: Cell,
    pub source: Cell,
    pub target: Cell,
    pub was_blocked: bool,
    /// Cell this particle will expand toward once another particle is
    /// expanded toward it (it is "pointed"). Set when a push chain is
    /// planned; cleared the moment the expansion starts.
    pub planned: Option<Cell>,
    pub state: AgentState,
    pub progress: f64,
}

impl Agent {
    pub fn new(id: u32, cell: Cell, color: u32) -> Self {
        Agent {
            id,
            color,
            pos: cell,
            source: cell,
            target: cell,
            was_blocked: false,
            planned: None,
            state: AgentState::Contracted,
            progress: 0.0,
        }
    }

    /// Contracted and not already part of a push chain.
    pub fn is_idle(&self) -> bool {
        self.state == AgentState::Contracted && self.planned.is_none()
    }

    /// Occupies a node and an edge (the paper's "expanded" state).
    pub fn is_expanded(&self) -> bool {
        !matches!(self.state, AgentState::Contracted | AgentState::Solidified)
    }

    /// `target_occupied`: is anyone in the target cell right now?
    pub fn begin_expansion(&mut self, target: Cell, target_occupied: bool) -> bool {
        if self.state != AgentState::Contracted {
            return false;
        }
        self.planned = None;
        self.target = target;
        self.source = self.pos;
        self.was_blocked = target_occupied;
        self.progress = 0.0;
        self.state = AgentState::Expanding;
        true
    }

    /// Freeze in place. Only ever called on idle (contracted) agents, so the
    /// agent's current cell is `pos`.
    ///
    /// NOTE: the JS version did `this.x = this.sourceX`, which teleported any
    /// particle that had already moved back to the cell it came FROM, leaving
    /// a stale entry in the occupancy map. Snapping to `pos` fixes that.
    pub fn solidify(&mut self) {
        self.state = AgentState::Solidified;
        self.source = self.pos;
        self.target = self.pos;
        self.progress = 0.0;
    }

    /// Advance the animation by `dt` seconds.
    ///
    /// `target_blocked`: is the target cell occupied by *another* agent?
    /// Returns `Some((from, to))` on the frame the move completes, so the
    /// simulator can update the occupancy map.
    pub fn advance(&mut self, dt: f64, target_blocked: bool) -> Option<(Cell, Cell)> {
        match self.state {
            AgentState::Solidified | AgentState::Contracted => return None,
            AgentState::Waiting => {
                // Hold the 40% "touch" pose until the occupant has left.
                if !target_blocked {
                    self.state = AgentState::FinishingExpansion;
                    self.progress = 0.0;
                }
                return None;
            }
            _ => {}
        }

        self.progress += dt * AGENT_SPEED * 2.0;
        // Tolerance so an action lasting exactly one step is not cut short by
        // floating-point rounding.
        if self.progress < 1.0 - 1e-9 {
            return None;
        }
        self.progress = 1.0;

        match self.state {
            AgentState::Expanding => {
                if target_blocked {
                    self.state = AgentState::Waiting;
                } else {
                    self.state = AgentState::Contracting;
                    self.progress = 0.0;
                }
                None
            }
            AgentState::FinishingExpansion => {
                self.state = AgentState::Contracting;
                self.progress = 0.0;
                None
            }
            AgentState::Contracting => {
                self.state = AgentState::Contracted;
                let from = self.source;
                self.pos = self.target;
                Some((from, self.target))
            }
            _ => None,
        }
    }

    /// Current render transform (port of `renderPose` + `stretch`).
    pub fn pose(&self) -> Pose {
        let start = cell_to_world(self.source);
        let end = cell_to_world(self.target);
        let t = BLOCKED_TOUCH_FRACTION;
        match self.state {
            AgentState::Expanding => {
                let eased = ease_in_out_cubic(self.progress);
                let s = eased * if self.was_blocked { t } else { 1.0 };
                stretch(start, end, s * 0.5, s)
            }
            AgentState::Waiting => stretch(start, end, t * 0.5, t),
            AgentState::FinishingExpansion => {
                let eased = ease_in_out_cubic(self.progress);
                let s = t + eased * (1.0 - t);
                stretch(start, end, s * 0.5, s)
            }
            AgentState::Contracting => {
                let eased = ease_in_out_cubic(self.progress);
                stretch(start, end, 0.5 + eased * 0.5, 1.0 - eased)
            }
            AgentState::Contracted | AgentState::Solidified => Pose {
                position: cell_to_world(self.pos),
                quaternion: [0.0, 0.0, 0.0, 1.0],
                scale: [1.0, 1.0, 1.0],
            },
        }
    }
}

fn stretch(start: [f64; 3], end: [f64; 3], lerp_t: f64, stretch_t: f64) -> Pose {
    let d = [end[0] - start[0], end[1] - start[1], end[2] - start[2]];
    let distance = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    let position = [
        start[0] + d[0] * lerp_t,
        start[1] + d[1] * lerp_t,
        start[2] + d[2] * lerp_t,
    ];
    let quaternion = if distance > 0.01 {
        let n = [d[0] / distance, d[1] / distance, d[2] / distance];
        look_along_z(n)
    } else {
        [0.0, 0.0, 0.0, 1.0]
    };
    let squeeze = 1.0 - stretch_t * 0.15;
    Pose { position, quaternion, scale: [squeeze, squeeze, 1.0 + distance * stretch_t] }
}

/// Shortest rotation taking +Z onto unit vector `n` (what `Object3D.lookAt`
/// does for the stretch axis; roll is irrelevant because x/y scale are equal).
fn look_along_z(n: [f64; 3]) -> [f64; 4] {
    let dot = n[2];
    if dot < -0.999_999 {
        return [0.0, 1.0, 0.0, 0.0]; // 180° about Y
    }
    // cross((0,0,1), n) = (-n.y, n.x, 0)
    let (x, y, z, w) = (-n[1], n[0], 0.0, 1.0 + dot);
    let len = (x * x + y * y + z * z + w * w).sqrt();
    [x / len, y / len, z / len, w / len]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rotate(q: [f64; 4], v: [f64; 3]) -> [f64; 3] {
        let (qx, qy, qz, qw) = (q[0], q[1], q[2], q[3]);
        let ix = qw * v[0] + qy * v[2] - qz * v[1];
        let iy = qw * v[1] + qz * v[0] - qx * v[2];
        let iz = qw * v[2] + qx * v[1] - qy * v[0];
        let iw = -qx * v[0] - qy * v[1] - qz * v[2];
        [
            ix * qw + iw * -qx + iy * -qz - iz * -qy,
            iy * qw + iw * -qy + iz * -qx - ix * -qz,
            iz * qw + iw * -qz + ix * -qy - iy * -qx,
        ]
    }

    #[test]
    fn look_rotation_points_z_at_target() {
        for n in [[1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, -1.0], [0.6, 0.0, 0.8]] {
            let r = rotate(look_along_z(n), [0.0, 0.0, 1.0]);
            for i in 0..3 {
                assert!((r[i] - n[i]).abs() < 1e-9, "{n:?} -> {r:?}");
            }
        }
    }

    #[test]
    fn full_move_cycle() {
        let mut a = Agent::new(0, (3, 3, 3), 0);
        assert!(a.begin_expansion((3, 2, 3), false));
        let mut arrived = None;
        for _ in 0..100 {
            if let Some(m) = a.advance(0.05, false) {
                arrived = Some(m);
                break;
            }
        }
        assert_eq!(arrived, Some(((3, 3, 3), (3, 2, 3))));
        assert!(a.is_idle());
        assert_eq!(a.pos, (3, 2, 3));
    }

    #[test]
    fn blocked_agent_waits_then_finishes() {
        let mut a = Agent::new(0, (3, 3, 3), 0);
        a.begin_expansion((3, 2, 3), true);
        for _ in 0..50 {
            a.advance(0.05, true);
        }
        assert_eq!(a.state, AgentState::Waiting);
        a.advance(0.05, false);
        assert_eq!(a.state, AgentState::FinishingExpansion);
    }
}
