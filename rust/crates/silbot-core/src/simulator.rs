//! The SILBOT fill simulation (port of `simulator.js`). Pure Rust: no
//! three.js, no DOM. JS reads back events and transforms after each update.

use std::collections::{HashMap, HashSet, VecDeque};

use crate::agent::{Agent, AgentState, Pose};
use crate::config::*;
use crate::lattice::{build_cavity_map, cell_to_world, Cell};
use crate::rng::Rng;
use crate::structure::{collect_solid_nodes, StructureNode};

/// Moves strictly restricted to the same and lower layers.
const DOWN: [Cell; 5] = [(0, -1, 0), (0, -1, 1), (0, -1, -1), (1, -1, 0), (-1, -1, 0)];
const SIDE: [Cell; 4] = [(1, 0, 0), (-1, 0, 0), (0, 0, 1), (0, 0, -1)];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PushResult {
    Success,
    Traffic,
    Trapped,
    /// One particle was frozen; stop everything else for this injection.
    Abort,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reach {
    Success,
    Traffic,
    Trapped,
}

#[derive(Clone, Copy)]
struct Move {
    cell: Cell,
    occupant: Option<u32>,
}

fn add(c: Cell, d: Cell) -> Cell {
    (c.0 + d.0, c.1 + d.1, c.2 + d.2)
}

pub struct Simulator {
    pub size: CavitySize,
    pub block: Block,
    cavity: HashSet<Cell>,
    structure: Vec<StructureNode>,

    /// Every agent ever created; index == agent id. Solidified ones stay here.
    agents: Vec<Agent>,
    /// Ids of agents that are still moving / movable, in creation order.
    active: Vec<u32>,
    occupancy: HashMap<Cell, u32>,
    walls: HashSet<Cell>,
    targeted: HashSet<Cell>,
    funnels: Vec<Cell>,

    is_auto_filling: bool,
    spawn_timer: f64,
    solidified_count: u32,
    speed_multiplier: f64,
    simulation_complete: bool,

    trapped_scan_timer: f64,
    solidify_queue: VecDeque<u32>,
    solidify_queue_timer: f64,
    is_finishing: bool,

    rng: Rng,

    // Outbox read by the JS layer each frame.
    logs: Vec<String>,
    spawned: Vec<u32>,
    solidified: Vec<u32>,
}

impl Simulator {
    pub fn new(size: CavitySize, seed: u64) -> Self {
        let block = size.block();
        let (cavity, _entry_nodes) = build_cavity_map(&block);
        let structure = collect_solid_nodes(&block, &cavity);
        let mut sim = Simulator {
            size,
            block,
            cavity,
            structure,
            agents: Vec::new(),
            active: Vec::new(),
            occupancy: HashMap::new(),
            walls: HashSet::new(),
            targeted: HashSet::new(),
            funnels: Vec::new(),
            is_auto_filling: false,
            spawn_timer: 0.0,
            solidified_count: 0,
            speed_multiplier: 1.0,
            simulation_complete: false,
            trapped_scan_timer: 0.0,
            solidify_queue: VecDeque::new(),
            solidify_queue_timer: 0.0,
            is_finishing: false,
            rng: Rng::new(seed),
            logs: Vec::new(),
            spawned: Vec::new(),
            solidified: Vec::new(),
        };
        sim.log(format!(
            "System initialized in {} mode. Awaiting input...",
            size.name().to_uppercase()
        ));
        sim
    }

    fn log(&mut self, msg: impl Into<String>) {
        self.logs.push(msg.into());
    }

    // ---------------------------------------------------------------- getters

    pub fn structure(&self) -> &[StructureNode] {
        &self.structure
    }
    pub fn agent(&self, id: u32) -> Option<&Agent> {
        self.agents.get(id as usize)
    }
    pub fn active_ids(&self) -> &[u32] {
        &self.active
    }
    pub fn agent_count(&self) -> usize {
        self.active.len()
    }
    pub fn solidified_count(&self) -> u32 {
        self.solidified_count
    }
    pub fn is_auto_filling(&self) -> bool {
        self.is_auto_filling
    }
    pub fn is_simulation_complete(&self) -> bool {
        self.simulation_complete
    }
    pub fn funnel_count(&self) -> usize {
        self.funnels.len()
    }
    pub fn take_logs(&mut self) -> Vec<String> {
        std::mem::take(&mut self.logs)
    }
    pub fn take_spawned(&mut self) -> Vec<u32> {
        std::mem::take(&mut self.spawned)
    }
    pub fn take_solidified(&mut self) -> Vec<u32> {
        std::mem::take(&mut self.solidified)
    }

    // --------------------------------------------------------------- controls

    pub fn set_speed(&mut self, speed: f64) {
        self.speed_multiplier = speed.max(0.0);
    }

    pub fn set_auto_fill(&mut self, on: bool) {
        self.is_auto_filling = on;
        if on {
            self.simulation_complete = false;
        }
    }

    /// Place a funnel on the structure node the user clicked (the InstancedMesh
    /// instance id). Returns the funnel's world position, or None if the node
    /// is not on top of the block or a funnel already sits in that column.
    pub fn place_funnel_at_structure_node(&mut self, index: usize) -> Option<[f64; 3]> {
        let node = *self.structure.get(index)?;
        if node.y < self.block.height - 2 {
            return None;
        }
        self.place_funnel(node.cell())
    }

    pub fn place_funnel(&mut self, cell: Cell) -> Option<[f64; 3]> {
        if self.funnels.iter().any(|f| f.0 == cell.0 && f.2 == cell.2) {
            return None;
        }
        self.funnels.push(cell);
        self.log(format!("Funnel placed at Grid({}, {}, {})", cell.0, cell.1, cell.2));
        let mut p = cell_to_world(cell);
        p[1] += FUNNEL_HEIGHT_OFFSET;
        Some(p)
    }

    /// Place up to `k` funnels on top-surface nodes that feed straight into the
    /// cavity, spread along the tunnel (used by the CLI and the tests, where
    /// there is no mouse to click with). Returns how many were placed.
    pub fn place_default_funnels(&mut self, k: usize) -> usize {
        let h = self.block.height;
        let depth = self.block.depth;
        let mut placed = 0;
        for slot in 0..k {
            // aim for evenly spaced depths: 1/2, then 1/4 and 3/4, ...
            let target_z = ((2 * slot + 1) as i32 * depth) / (2 * k as i32);
            let best = self
                .structure
                .iter()
                .enumerate()
                .filter(|(_, n)| n.y >= h - 2)
                .filter(|(_, n)| {
                    let spawn = (n.x, n.y + 1, n.z);
                    DOWN.iter().chain(SIDE.iter()).any(|&d| self.cavity.contains(&add(spawn, d)))
                })
                .filter(|(_, n)| !self.funnels.iter().any(|f| f.0 == n.x && f.2 == n.z))
                .min_by_key(|(_, n)| (n.z - target_z).abs())
                .map(|(i, _)| i);
            if let Some(i) = best {
                if self.place_funnel_at_structure_node(i).is_some() {
                    placed += 1;
                }
            }
        }
        placed
    }

    pub fn remove_funnels(&mut self) {
        self.funnels.clear();
        self.log("All funnels removed.");
    }

    // ------------------------------------------------------------- internals

    fn is_idle(&self, id: u32) -> bool {
        self.agents[id as usize].is_idle()
    }

    fn create_agent_at(&mut self, cell: Cell) -> u32 {
        let id = self.agents.len() as u32;
        let color = CHANNEL_COLORS[self.rng.below(CHANNEL_COLORS.len())];
        self.agents.push(Agent::new(id, cell, color));
        self.occupancy.insert(cell, id);
        self.active.push(id);
        self.spawned.push(id);
        id
    }

    fn begin_expansion(&mut self, id: u32, target: Cell) {
        let occupied = self.occupancy.contains_key(&target);
        if self.agents[id as usize].begin_expansion(target, occupied) {
            // Reserve the cell immediately. (The JS version only rebuilt this set
            // once per frame, so with several funnels two particles could claim the
            // same empty cell in the same frame.)
            self.targeted.insert(target);
        }
    }

    /// The ONLY place a particle turns into a solid wall piece.
    fn make_solid(&mut self, id: u32) {
        let agent = &mut self.agents[id as usize];
        agent.solidify();
        let cell = agent.pos;

        self.cavity.remove(&cell);
        self.walls.insert(cell);
        if self.occupancy.get(&cell) == Some(&id) {
            self.occupancy.remove(&cell);
        }
        self.active.retain(|&a| a != id);
        self.solidified_count += 1;
        self.solidified.push(id);

        if self.solidified_count % 10 == 0 {
            let n = self.solidified_count;
            self.log(format!("Milestone: {n} particles packed into the cavity."));
        }
    }

    fn open_cell(&self, c: Cell) -> bool {
        self.cavity.contains(&c) && !self.walls.contains(&c)
    }

    fn candidate_moves(&mut self, from: Cell, dirs: &[Cell]) -> Vec<Move> {
        let mut moves: Vec<Move> = dirs
            .iter()
            .map(|&d| add(from, d))
            .filter(|&c| self.open_cell(c))
            .map(|cell| Move { cell, occupant: self.occupancy.get(&cell).copied() })
            .collect();
        self.rng.shuffle(&mut moves);
        moves
    }

    fn inject_particle(&mut self, funnel: Cell) {
        let spawn = (funnel.0, funnel.1 + 1, funnel.2);
        if self.walls.contains(&spawn) || self.targeted.contains(&spawn) {
            return;
        }
        match self.occupancy.get(&spawn).copied() {
            Some(occ) => {
                if self.is_idle(occ) {
                    // The funnel acts as the initial "push".
                    let mut visited = HashSet::new();
                    let res = self.try_push(occ, &mut visited);
                    if res == PushResult::Trapped
                        && self.agents[occ as usize].pos.1 < self.block.height - 2
                    {
                        self.make_solid(occ);
                    }
                }
            }
            None => {
                self.create_agent_at(spawn);
            }
        }
    }

    /// Recursive push. If the whole chain of idle particles is genuinely
    /// blocked, exactly ONE particle (the deepest with nowhere to go) is frozen
    /// and we ABORT so nothing else freezes in the same call.
    fn try_push(&mut self, id: u32, visited: &mut HashSet<u32>) -> PushResult {
        if !self.is_idle(id) {
            return PushResult::Traffic;
        }
        if !visited.insert(id) {
            return PushResult::Trapped;
        }

        let pos = self.agents[id as usize].pos;
        let mut ordered = self.candidate_moves(pos, &DOWN);
        ordered.extend(self.candidate_moves(pos, &SIDE));

        let mut hit_traffic = false;
        for m in ordered {
            let occ = match m.occupant {
                None => {
                    if !self.targeted.contains(&m.cell) {
                        self.begin_expansion(id, m.cell);
                        return PushResult::Success;
                    }
                    hit_traffic = true;
                    continue;
                }
                Some(occ) => occ,
            };

            if !self.is_idle(occ) || visited.contains(&occ) {
                hit_traffic = true;
                continue;
            }

            match self.try_push(occ, visited) {
                PushResult::Success => {
                    self.begin_expansion(id, m.cell);
                    return PushResult::Success;
                }
                PushResult::Traffic => hit_traffic = true,
                PushResult::Trapped => {
                    if self.agents[occ as usize].pos.1 < self.block.height - 2 {
                        self.make_solid(occ);
                        return PushResult::Abort;
                    }
                    hit_traffic = true;
                }
                PushResult::Abort => return PushResult::Abort,
            }
        }

        if hit_traffic {
            PushResult::Traffic
        } else {
            PushResult::Trapped
        }
    }

    /// "Is there truly no space anywhere on my layer or below, reachable through
    /// idle neighbours?" Read-only. Same answer as the recursive JS version,
    /// written as an explicit stack so it can never overflow.
    pub fn check_trapped(&self, start: u32) -> Reach {
        if !self.is_idle(start) {
            return Reach::Traffic;
        }
        let mut visited = HashSet::from([start]);
        let mut stack = vec![start];
        let mut hit_traffic = false;

        while let Some(id) = stack.pop() {
            let pos = self.agents[id as usize].pos;
            for &d in DOWN.iter().chain(SIDE.iter()) {
                let n = add(pos, d);
                if !self.open_cell(n) {
                    continue;
                }
                match self.occupancy.get(&n) {
                    None => return Reach::Success,
                    Some(&occ) => {
                        if !self.is_idle(occ) {
                            hit_traffic = true;
                        } else if visited.insert(occ) {
                            stack.push(occ);
                        }
                    }
                }
            }
        }

        if hit_traffic {
            Reach::Traffic
        } else {
            Reach::Trapped
        }
    }

    /// Freezes at most ONE quietly boxed-in particle per call, so particles
    /// never appear to solidify "together" during normal filling.
    fn scan_for_stranded_agent(&mut self) -> bool {
        let top = self.block.height - 2;
        let found = self.active.iter().copied().find(|&id| {
            let a = &self.agents[id as usize];
            a.is_idle() && a.pos.1 < top && self.check_trapped(id) == Reach::Trapped
        });
        match found {
            Some(id) => {
                self.make_solid(id);
                true
            }
            None => false,
        }
    }

    fn check_if_simulation_complete(&self) -> bool {
        if self.active.is_empty() || self.active.iter().any(|&id| !self.is_idle(id)) {
            return false;
        }
        for f in &self.funnels {
            let spawn = (f.0, f.1 + 1, f.2);
            match self.occupancy.get(&spawn) {
                None if !self.walls.contains(&spawn) => return false,
                Some(&occ) if self.check_trapped(occ) == Reach::Success => return false,
                _ => {}
            }
        }
        true
    }

    /// Queue the stragglers instead of freezing them all in one frame.
    fn force_solidify_all(&mut self) {
        if self.is_finishing {
            return;
        }
        self.is_finishing = true;
        self.is_auto_filling = false;
        self.solidify_queue = self.active.iter().copied().collect();
        self.solidify_queue_timer = 0.0;
        self.log("Cavity filled! Settling the last stranded particles one by one...");
    }

    fn process_solidify_queue(&mut self, dt: f64) {
        if self.solidify_queue.is_empty() {
            if self.is_finishing {
                self.is_finishing = false;
                self.simulation_complete = true;
                self.log("All particles solidified. Structure complete.");
            }
            return;
        }
        self.solidify_queue_timer += dt;
        if self.solidify_queue_timer >= SOLIDIFY_QUEUE_INTERVAL {
            self.solidify_queue_timer = 0.0;
            if let Some(id) = self.solidify_queue.pop_front() {
                if self.agents[id as usize].state != AgentState::Solidified {
                    self.make_solid(id);
                }
            }
        }
    }

    fn update_agent(&mut self, id: u32, dt: f64) {
        let agent = &self.agents[id as usize];
        let blocked = self.occupancy.get(&agent.target).is_some_and(|&o| o != id);
        if let Some((from, to)) = self.agents[id as usize].advance(dt, blocked) {
            self.occupancy.remove(&from);
            self.occupancy.insert(to, id);
        }
    }

    /// One simulation tick. `dt` is real seconds since the last frame.
    pub fn update(&mut self, dt: f64) {
        let dt = dt * self.speed_multiplier;

        self.targeted.clear();
        for &id in &self.active {
            let a = &self.agents[id as usize];
            if !a.is_idle() {
                self.targeted.insert(a.target);
            }
        }

        // Funnel injection is the only thing that actively pushes particles.
        if self.is_auto_filling && !self.funnels.is_empty() && !self.simulation_complete {
            self.spawn_timer += dt;
            if self.spawn_timer >= SPAWN_INTERVAL {
                self.spawn_timer = 0.0;
                for f in self.funnels.clone() {
                    self.inject_particle(f);
                }
            }
        }

        for id in self.active.clone() {
            self.update_agent(id, dt);
        }

        if !self.is_finishing {
            self.trapped_scan_timer += dt;
            if self.trapped_scan_timer >= TRAPPED_SCAN_INTERVAL {
                self.trapped_scan_timer = 0.0;
                self.scan_for_stranded_agent();
            }
        }

        self.process_solidify_queue(dt);

        if self.is_auto_filling
            && !self.simulation_complete
            && !self.is_finishing
            && self.check_if_simulation_complete()
        {
            self.force_solidify_all();
        }
    }

    /// Render transforms for every active agent, 10 floats each, in the same
    /// order as `active_ids()`.
    pub fn active_transforms(&self) -> Vec<f32> {
        let mut out = Vec::with_capacity(self.active.len() * Pose::FLOATS);
        for &id in &self.active {
            self.agents[id as usize].pose().write_to(&mut out);
        }
        out
    }

    /// Consistency check used by the tests.
    #[cfg(test)]
    fn assert_invariants(&self) {
        for (&cell, &id) in &self.occupancy {
            let a = &self.agents[id as usize];
            assert_ne!(a.state, AgentState::Solidified, "solid agent left in occupancy");
            assert_eq!(a.pos, cell, "occupancy points at wrong cell for agent {id}");
            assert!(!self.walls.contains(&cell), "wall and agent share {cell:?}");
        }
        for &id in &self.active {
            let a = &self.agents[id as usize];
            assert_eq!(self.occupancy.get(&a.pos), Some(&id), "agent {id} missing from occupancy");
        }
        assert_eq!(self.active.len() + self.solidified_count as usize, self.agents.len());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// First top-surface node whose spawn cell can drop straight into the cavity.
    fn good_funnel_node(sim: &Simulator) -> usize {
        let h = sim.block.height;
        let mid = sim.block.depth / 2;
        sim.structure
            .iter()
            .enumerate()
            .filter(|(_, n)| n.y >= h - 2)
            .filter(|(_, n)| {
                let spawn = (n.x, n.y + 1, n.z);
                DOWN.iter().chain(SIDE.iter()).any(|&d| sim.cavity.contains(&add(spawn, d)))
            })
            .min_by_key(|(_, n)| (n.z - mid).abs())
            .map(|(i, _)| i)
            .expect("no usable funnel node")
    }

    fn run_to_completion(size: CavitySize, seed: u64, funnels: usize) -> Simulator {
        let mut sim = Simulator::new(size, seed);
        let first = good_funnel_node(&sim);
        assert!(sim.place_funnel_at_structure_node(first).is_some());
        // extra funnels further along the tunnel
        let h = sim.block.height;
        let extra: Vec<usize> = sim
            .structure
            .iter()
            .enumerate()
            .filter(|(_, n)| n.y >= h - 2 && n.is_cut_edge && n.z % 7 == 3)
            .map(|(i, _)| i)
            .collect();
        for &i in extra.iter().take(funnels.saturating_sub(1)) {
            sim.place_funnel_at_structure_node(i);
        }
        sim.set_auto_fill(true);
        sim.set_speed(20.0);
        for step in 0..200_000 {
            sim.update(1.0 / 60.0);
            if step % 50 == 0 {
                sim.assert_invariants();
            }
            if sim.is_simulation_complete() {
                break;
            }
        }
        sim.assert_invariants();
        sim
    }

    #[test]
    fn small_cavity_fills_and_finishes() {
        let sim = run_to_completion(CavitySize::Small, 1, 1);
        assert!(sim.is_simulation_complete(), "never finished");
        assert_eq!(sim.agent_count(), 0);
        assert!(sim.solidified_count() > 20, "only {} solidified", sim.solidified_count());
    }

    #[test]
    fn multiple_funnels_never_double_book_a_cell() {
        for seed in 1..4 {
            let sim = run_to_completion(CavitySize::Small, seed, 3);
            assert!(sim.is_simulation_complete());
        }
    }

    #[test]
    fn big_cavity_finishes() {
        let sim = run_to_completion(CavitySize::Big, 7, 2);
        assert!(sim.is_simulation_complete());
    }

    #[test]
    fn funnel_rules() {
        let mut sim = Simulator::new(CavitySize::Small, 1);
        let low = sim.structure.iter().position(|n| n.y < sim.block.height - 2).unwrap();
        assert!(sim.place_funnel_at_structure_node(low).is_none(), "funnel below top accepted");
        let top = good_funnel_node(&sim);
        assert!(sim.place_funnel_at_structure_node(top).is_some());
        assert!(sim.place_funnel_at_structure_node(top).is_none(), "duplicate column accepted");
        sim.remove_funnels();
        assert_eq!(sim.funnel_count(), 0);
    }
}
