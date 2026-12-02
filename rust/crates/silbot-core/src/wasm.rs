//! The JavaScript-facing API. Thin wrapper around [`Simulator`]; all data
//! crosses the boundary as numbers, strings or typed arrays.

use wasm_bindgen::prelude::*;

use crate::agent::Pose;
use crate::config::{self, CavitySize};
use crate::lattice::cell_to_world;
use crate::Simulator;

#[wasm_bindgen]
pub struct SilbotEngine {
    sim: Simulator,
}

#[wasm_bindgen]
impl SilbotEngine {
    /// `size`: "big" or "small". `seed`: any number (e.g. from Math.random()).
    #[wasm_bindgen(constructor)]
    pub fn new(size: &str, seed: f64) -> SilbotEngine {
        SilbotEngine { sim: Simulator::new(CavitySize::parse(size), seed as u64) }
    }

    // ---- static configuration --------------------------------------------

    pub fn size_name(&self) -> String {
        self.sim.size.name().to_string()
    }
    pub fn block_width(&self) -> i32 {
        self.sim.block.width
    }
    pub fn block_height(&self) -> i32 {
        self.sim.block.height
    }
    pub fn block_depth(&self) -> i32 {
        self.sim.block.depth
    }
    pub fn sphere_radius(&self) -> f64 {
        config::SPHERE_RADIUS
    }
    pub fn background_color(&self, dark: bool) -> u32 {
        if dark { config::BACKGROUND_DARK } else { config::BACKGROUND }
    }
    pub fn wall_color(&self) -> u32 {
        config::colors::WALL
    }

    // ---- the solid block ---------------------------------------------------

    pub fn structure_count(&self) -> usize {
        self.sim.structure().len()
    }
    /// World positions, 3 floats per node, in InstancedMesh instance order.
    pub fn structure_positions(&self) -> Vec<f32> {
        let mut out = Vec::with_capacity(self.sim.structure().len() * 3);
        for n in self.sim.structure() {
            out.extend(cell_to_world(n.cell()).iter().map(|&v| v as f32));
        }
        out
    }
    /// 0xRRGGBB colour per node, same order as positions.
    pub fn structure_colors(&self) -> Vec<u32> {
        self.sim.structure().iter().map(|n| n.color).collect()
    }

    // ---- funnels -----------------------------------------------------------

    /// Returns the funnel's world position [x, y, z], or an empty array if
    /// the node is not on top or the column already has a funnel.
    pub fn place_funnel_at_structure_node(&mut self, index: usize) -> Vec<f32> {
        self.sim
            .place_funnel_at_structure_node(index)
            .map(|p| p.iter().map(|&v| v as f32).collect())
            .unwrap_or_default()
    }
    pub fn remove_funnels(&mut self) {
        self.sim.remove_funnels();
    }
    pub fn funnel_count(&self) -> usize {
        self.sim.funnel_count()
    }

    // ---- simulation control ------------------------------------------------

    pub fn set_auto_fill(&mut self, on: bool) {
        self.sim.set_auto_fill(on);
    }
    pub fn is_auto_filling(&self) -> bool {
        self.sim.is_auto_filling()
    }
    pub fn set_speed(&mut self, speed: f64) {
        self.sim.set_speed(speed);
    }
    pub fn update(&mut self, dt: f64) {
        self.sim.update(dt);
    }
    pub fn is_simulation_complete(&self) -> bool {
        self.sim.is_simulation_complete()
    }
    pub fn agent_count(&self) -> usize {
        self.sim.agent_count()
    }
    pub fn solidified_count(&self) -> u32 {
        self.sim.solidified_count()
    }
    /// Number of completed rounds. A round lasts as long as one expansion or
    /// contraction, so every particle can act once in it.
    pub fn round_number(&self) -> u32 {
        self.sim.round_number()
    }
    /// The last completed round: [round number, particles that expanded in
    /// it, particles that contracted in it, expanded particles at its end,
    /// contracted particles at its end].
    pub fn last_round(&self) -> Vec<u32> {
        let r = self.sim.last_round();
        vec![r.number, r.expanded, r.contracted, r.expanded_now, r.contracted_now]
    }
    /// State counts ordered as contracted, expanding, waiting,
    /// finishing expansion, contracting, and solidified.
    pub fn state_counts(&self) -> Vec<u32> {
        self.sim.state_counts().to_vec()
    }

    // ---- per-frame read-back -------------------------------------------------

    /// Ids of agents created since the last call (create a mesh for each).
    pub fn drain_spawned(&mut self) -> Vec<u32> {
        self.sim.take_spawned()
    }
    /// Ids of agents that turned solid since the last call.
    pub fn drain_solidified(&mut self) -> Vec<u32> {
        self.sim.take_solidified()
    }
    /// New log lines, joined by '\n' (empty string if none).
    pub fn drain_logs(&mut self) -> String {
        self.sim.take_logs().join("\n")
    }
    pub fn agent_color(&self, id: u32) -> u32 {
        self.sim.agent(id).map_or(0, |a| a.color)
    }
    /// One agent's transform: [px,py,pz, qx,qy,qz,qw, sx,sy,sz].
    pub fn agent_transform(&self, id: u32) -> Vec<f32> {
        let mut out = Vec::with_capacity(Pose::FLOATS);
        if let Some(a) = self.sim.agent(id) {
            a.pose().write_to(&mut out);
        }
        out
    }
    pub fn active_ids(&self) -> Vec<u32> {
        self.sim.active_ids().to_vec()
    }
    /// 10 floats per active agent, same order as `active_ids()`.
    pub fn active_transforms(&self) -> Vec<f32> {
        self.sim.active_transforms()
    }
}

// =====================================================================
// Planar paper model (D'Angelo et al., AAMAS 2020): LESC / CHLE.
// =====================================================================

use crate::planar::json::{esc, hex as jhex};
use crate::planar::lattice::{Hex, DIRS};
use crate::planar::rules::LocalAction;
use crate::planar::sim::{Action, Options as PlanarOptions, PlanarSim};
use crate::planar::view::offsets;
use crate::planar::{spec, Algo, ContractRule, Sched, Walls};

/// Presets as JSON: [{"name":..,"description":..}, ...]
#[wasm_bindgen]
pub fn planar_presets() -> String {
    let items: Vec<String> = spec::PRESETS
        .iter()
        .map(|(n, d)| format!(r#"{{"name":{},"description":{}}}"#, esc(n), esc(d)))
        .collect();
    format!("[{}]", items.join(","))
}

fn flat(v: impl IntoIterator<Item = Hex>) -> Vec<i32> {
    v.into_iter().flat_map(|h| [h.0, h.1]).collect()
}

#[wasm_bindgen]
pub struct PlanarEngine {
    nodes: Vec<Hex>,
    opts: PlanarOptions,
    sim: PlanarSim,
}

#[wasm_bindgen]
impl PlanarEngine {
    /// spec: preset | random:N,H,SEED | ASCII art | "q,r q,r ...".
    /// algo: chle|lesc · sched: async|seq · walls: occupied|contracted ·
    /// contract: any-empty|in-only · delay: async Act deferral (0 = none).
    #[wasm_bindgen(constructor)]
    pub fn new(
        spec_text: &str,
        algo: &str,
        sched: &str,
        seed: f64,
        walls: &str,
        contract: &str,
        delay: u32,
    ) -> Result<PlanarEngine, JsValue> {
        let err = |m: String| JsValue::from_str(&m);
        let nodes = spec::parse(spec_text).map_err(err)?;
        let mut opts = PlanarOptions::new(Algo::parse(algo).ok_or_else(|| err(format!("unknown algorithm {algo}")))?);
        opts.sched = Sched::parse(sched).ok_or_else(|| err(format!("unknown scheduler {sched}")))?;
        opts.walls = Walls::parse(walls).ok_or_else(|| err(format!("unknown walls option {walls}")))?;
        opts.contract = ContractRule::parse(contract).ok_or_else(|| err(format!("unknown contract option {contract}")))?;
        opts.seed = seed as u64;
        opts.delay = delay;
        let sim = PlanarSim::new(nodes.clone(), opts.clone()).map_err(err)?;
        Ok(PlanarEngine { nodes, opts, sim })
    }

    pub fn reset(&mut self) {
        self.sim = PlanarSim::new(self.nodes.clone(), self.opts.clone()).expect("validated at construction");
    }

    /// One scheduler event (a Look or an Act). False once finished.
    pub fn step(&mut self) -> bool {
        self.sim.step()
    }

    /// Up to `n` events; returns how many happened.
    pub fn step_many(&mut self, n: u32) -> u32 {
        let mut k = 0;
        while k < n && self.sim.step() {
            k += 1;
        }
        k
    }

    /// Replay: rebuild from the start and advance to event index `target`.
    /// Runs are deterministic from the seed, so this reproduces the same history.
    pub fn seek(&mut self, target: f64) {
        let target = target.max(0.0) as u64;
        if target < self.sim.events() {
            self.reset();
        }
        while self.sim.events() < target && self.sim.step() {}
    }

    pub fn events(&self) -> f64 {
        self.sim.events() as f64
    }
    pub fn rounds(&self) -> f64 {
        self.sim.rounds() as f64
    }
    pub fn is_finished(&self) -> bool {
        self.sim.is_finished()
    }
    pub fn particle_count(&self) -> usize {
        self.sim.particles().len()
    }

    /// Per particle: [q, r, expDir|-1, pendingKind (0 none, 1 expand, 2 contract), pendingDir|-1].
    pub fn snapshot(&self) -> Vec<i32> {
        self.sim.snapshot()
    }
    pub fn hole_nodes(&mut self) -> Vec<i32> {
        let mut v: Vec<Hex> = self.sim.hole_set().iter().copied().collect();
        v.sort();
        flat(v)
    }
    pub fn semi_nodes(&self) -> Vec<i32> {
        flat(self.sim.semi_occupied())
    }
    pub fn initial_nodes(&self) -> Vec<i32> {
        flat(self.sim.initial().iter().copied())
    }
    pub fn particle_at(&self, q: i32, r: i32) -> i32 {
        self.sim.particle_at((q, r)).map_or(-1, |i| i as i32)
    }
    pub fn status_json(&mut self) -> String {
        self.sim.status().to_json()
    }
    pub fn last_event_json(&self) -> String {
        self.sim.last_event().map_or("null".into(), |e| e.to_json())
    }
    /// The most recently ended round: its moves and the configuration when it
    /// ended ("null" before the first round ends).
    pub fn last_round_json(&self) -> String {
        self.sim.last_round().map_or("null".into(), |r| r.to_json())
    }

    /// Everything particle `i` senses and decides, for the inspector.
    pub fn inspect_json(&mut self, i: usize) -> String {
        if i >= self.sim.particles().len() {
            return "null".into();
        }
        let p = self.sim.particles()[i].clone();
        let view = self.sim.view_of(i);
        let an = self.sim.analyse(i);
        let o = p.orient;
        let cells: Vec<String> = offsets()
            .into_iter()
            .map(|l| {
                let g = o.to_global_offset(l);
                format!(
                    r#"{{"at":{},"label":"{}"}}"#,
                    jhex((p.node.0 + g.0, p.node.1 + g.1)),
                    view.get(l).letter()
                )
            })
            .collect();
        let considered: Vec<String> = an.considered.iter().map(|&l| o.to_global_dir(l).to_string()).collect();
        let decision = match an.decision {
            None => "null".to_string(),
            Some(d) => match d.action {
                LocalAction::Expand(l) => {
                    format!(r#"{{"kind":"expand","dir":{},"rule":{}}}"#, o.to_global_dir(l), esc(d.rule.label()))
                }
                LocalAction::Contract => format!(r#"{{"kind":"contract","rule":{}}}"#, esc(d.rule.label())),
            },
        };
        let pending = match p.pending {
            None => "null".to_string(),
            Some(x) => match x.action {
                Action::Expand(d) => format!(r#"{{"kind":"expand","dir":{d},"rule":{}}}"#, esc(x.rule.label())),
                Action::Contract => format!(r#"{{"kind":"contract","rule":{}}}"#, esc(x.rule.label())),
            },
        };
        format!(
            concat!(
                r#"{{"particle":{},"node":{},"expanded":{},"orient":{{"rot":{},"mirror":{}}},"cells":[{}],"#,
                r#""considered":[{}],"connected":{},"in_pi":{},"decision":{},"reason":{},"pending":{},"dirs":{}}}"#
            ),
            i,
            jhex(p.node),
            p.exp.map_or(-1, |d| d as i32),
            o.rot,
            o.mirror,
            cells.join(","),
            considered.join(","),
            an.connected,
            an.in_pi,
            decision,
            esc(&an.reason),
            pending,
            crate::planar::json::hexes(&DIRS)
        )
    }

    /// Current particle nodes as ASCII art (paste back in as a configuration).
    pub fn initial_art(&self) -> String {
        let set: std::collections::HashSet<Hex> = self.nodes.iter().copied().collect();
        spec::render_art(self.nodes.iter().copied(), |h| set.contains(&h).then_some('o'))
    }
}
