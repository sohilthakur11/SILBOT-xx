//! Every tunable number in the simulator lives here (port of `config.js`).

/// Which cavity the user picked (`?size=small` / `?size=big` in the URL).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CavitySize {
    Big,
    Small,
}

impl CavitySize {
    /// Anything other than "small" falls back to Big, like the original.
    pub fn parse(s: &str) -> Self {
        if s.trim().eq_ignore_ascii_case("small") {
            CavitySize::Small
        } else {
            CavitySize::Big
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            CavitySize::Big => "big",
            CavitySize::Small => "small",
        }
    }

    pub fn block(self) -> Block {
        match self {
            CavitySize::Big => BLOCK_BIG,
            CavitySize::Small => BLOCK_SMALL,
        }
    }
}

/// Dimensions of the solid block (in lattice cells).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Block {
    pub width: i32,
    pub height: i32,
    pub depth: i32,
}

pub const BLOCK_BIG: Block = Block { width: 14, height: 12, depth: 30 };
pub const BLOCK_SMALL: Block = Block { width: 10, height: 10, depth: 16 };

/// FCC / close-packed lattice spacing.
pub mod lattice {
    pub const DX: f64 = 1.0;
    /// sqrt(3) / 2
    pub const DY: f64 = 0.866_025_403_784_438_6;
    /// sqrt(6) / 3
    pub const DZ: f64 = 0.816_496_580_927_726;
    pub const OFFSET_Y: f64 = 0.5;
    pub const OFFSET_Z_X: f64 = 0.5;
    /// 1 / (2 * sqrt(3))
    pub const OFFSET_Z_Y: f64 = 0.288_675_134_594_812_87;
}

pub const CHANNEL_COLORS: [u32; 5] = [0xef4444, 0x3b82f6, 0x10b981, 0xf59e0b, 0x8b5cf6];
pub const CHANNEL_COUNT: usize = CHANNEL_COLORS.len();

pub const AGENT_SPEED: f64 = 1.2;
pub const SPHERE_RADIUS: f64 = 0.44;
/// Simulated seconds one action (an expansion or a contraction) takes. This is
/// also the length of one round: every particle can be activated and finish
/// one action within it.
pub const ROUND_DURATION: f64 = 1.0 / (AGENT_SPEED * 2.0);
/// Upper bound on simulation steps per rendered frame at high speed.
pub const MAX_STEPS_PER_FRAME: u32 = 32;

pub const BACKGROUND: u32 = 0xeef2f5;
pub const BACKGROUND_DARK: u32 = 0x0f172a;

pub mod colors {
    pub const STRUCTURE: u32 = 0xe2e8f0;
    pub const WALL: u32 = 0x94a3b8;
    pub const TOP: u32 = 0xb4a4c4;
    pub const CUT_EDGE: u32 = 0x8a7a9e;
}

/// Seconds between funnel injections.
pub const SPAWN_INTERVAL: f64 = 0.2;
/// Seconds between scans for a particle that has quietly run out of room.
pub const TRAPPED_SCAN_INTERVAL: f64 = 0.35;
/// Seconds between end-of-fill solidifications (stops the cavity going grey in one frame).
pub const SOLIDIFY_QUEUE_INTERVAL: f64 = 0.08;
/// How far (0..1) a particle stretches toward an occupied cell before it waits.
pub const BLOCKED_TOUCH_FRACTION: f64 = 0.40;
/// How high above the clicked node the funnel cone is drawn (world units).
pub const FUNNEL_HEIGHT_OFFSET: f64 = 1.8;
