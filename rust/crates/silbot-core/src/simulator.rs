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

/// What happened in one completed round, plus the particle states at its end.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RoundStats {
    pub number: u32,
    /// Particles that started an expansion during the round.
    pub expanded: u32,
    /// Particles that finished contracting into their new node during the round.
    pub contracted: u32,
    /// Particles in the contracted / expanded state when the round ended.
    pub contracted_now: u32,
    pub expanded_now: u32,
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
    round_number: u32,
    expanded_this_round: u32,
    contracted_this_round: u32,
    round_timer: f64,
    last_round: RoundStats,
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
            round_number: 0,
            expanded_this_round: 0,
            contracted_this_round: 0,
            round_timer: 0.0,
            last_round: RoundStats::default(),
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
    /// Number of completed rounds.
    pub fn round_number(&self) -> u32 {
        self.round_number
    }
    /// Statistics of the most recently completed round.
    pub fn last_round(&self) -> RoundStats {
        self.last_round
    }
    /// Counts by state: contracted, expanding, waiting, finishing expansion,
    /// contracting, solidified.
    pub fn state_counts(&self) -> [u32; 6] {
        let mut counts = [0; 6];
        for agent in &self.agents {
            let index = match agent.state {
                AgentState::Contracted => 0,
                AgentState::Expanding => 1,
                AgentState::Waiting => 2,
                AgentState::FinishingExpansion => 3,
                AgentState::Contracting => 4,
                AgentState::Solidified => 5,
            };
            counts[index] += 1;
        }
        counts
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

    pub fn remove_funnels(&mut self) {
        self.funnels.clear();
        self.log("All funnels removed.");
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
            self.expanded_this_round += 1;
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
                    let res = self.try_push(occ);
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

    /// Find a complete push chain (with backtracking) before anything moves,
    /// then start it from the pushed end only.
    ///
    /// Only `id`, the particle the funnel pushes, expands now. Every other
    /// particle on the chain just remembers its direction (`planned`) and
    /// expands when the particle behind it is expanded toward it, so the
    /// expansion wave always travels outward from the funnel and never starts
    /// in the middle. Contractions then run back from the free end.
    fn try_push(&mut self, id: u32) -> PushResult {
        let mut chain = Vec::new();
        let mut visited = HashSet::new();
        if !self.find_push_chain(id, &mut visited, &mut chain) {
            // No route right now: either nothing is reachable at all, or the
            // way is only blocked by particles that are still moving.
            return match self.check_trapped(id) {
                Reach::Trapped => PushResult::Trapped,
                _ => PushResult::Traffic,
            };
        }
        for (agent, target) in chain {
            if agent == id {
                self.begin_expansion(agent, target);
            } else {
                self.agents[agent as usize].planned = Some(target);
                // Keeps the free cell at the end of the chain reserved.
                self.targeted.insert(target);
            }
        }
        PushResult::Success
    }

    /// A contracted particle on a planned chain expands only once it is
    /// "pointed": another particle is fully expanded toward its node.
    fn start_pointed_expansions(&mut self) {
        let pointed: HashSet<Cell> = self
            .active
            .iter()
            .map(|&id| &self.agents[id as usize])
            .filter(|a| a.state == AgentState::Waiting)
            .map(|a| a.target)
            .collect();
        if pointed.is_empty() {
            return;
        }
        for id in self.active.clone() {
            let a = &self.agents[id as usize];
            if a.state != AgentState::Contracted || !pointed.contains(&a.pos) {
                continue;
            }
            if let Some(target) = a.planned {
                self.begin_expansion(id, target);
            }
        }
    }

    /// Depth-first search, with backtracking, for a route from `id` through
    /// idle particles to a free cell (lower cells are tried first). On success
    /// `chain` holds (particle, cell it moves into) from the free end back to
    /// `id`.
    ///
    /// `visited` covers the whole search, not just the current path: a
    /// particle that already failed to reach a free cell cannot succeed when
    /// reached by another route, and re-exploring it makes the search
    /// exponential once the cavity is packed.
    fn find_push_chain(
        &mut self,
        id: u32,
        visited: &mut HashSet<u32>,
        chain: &mut Vec<(u32, Cell)>,
    ) -> bool {
        if !self.is_idle(id) || !visited.insert(id) {
            return false;
        }

        let pos = self.agents[id as usize].pos;
        let mut ordered = self.candidate_moves(pos, &DOWN);
        ordered.extend(self.candidate_moves(pos, &SIDE));

        for m in ordered {
            let found = match m.occupant {
                None => !self.targeted.contains(&m.cell),
                Some(occ) => self.find_push_chain(occ, visited, chain),
            };
            if found {
                chain.push((id, m.cell));
                return true;
            }
        }
        false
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
            self.contracted_this_round += 1;
        }
    }

    /// Close the current round: publish its statistics and start a new one.
    fn finish_round(&mut self) {
        self.round_number = self.round_number.saturating_add(1);
        let mut stats = RoundStats {
            number: self.round_number,
            expanded: self.expanded_this_round,
            contracted: self.contracted_this_round,
            ..RoundStats::default()
        };
        for &id in &self.active {
            if self.agents[id as usize].is_expanded() {
                stats.expanded_now += 1;
            } else {
                stats.contracted_now += 1;
            }
        }
        self.last_round = stats;
        self.expanded_this_round = 0;
        self.contracted_this_round = 0;

        if stats.expanded > 0 || stats.contracted > 0 {
            self.log(format!(
                "Round {}: {} expanded, {} contracted | now {} expanded, {} contracted, {} solid",
                stats.number,
                stats.expanded,
                stats.contracted,
                stats.expanded_now,
                stats.contracted_now,
                self.solidified_count
            ));
        }
    }

    /// Advance the simulation. `dt` is real seconds since the last frame. At
    /// high speed the frame is split into steps no longer than one round, so
    /// no round is skipped.
    pub fn update(&mut self, dt: f64) {
        let total = dt * self.speed_multiplier;
        if total <= 0.0 {
            return;
        }
        let steps = ((total / ROUND_DURATION - 1e-9).ceil() as u32).clamp(1, MAX_STEPS_PER_FRAME);
        let dt = total / f64::from(steps);
        for _ in 0..steps {
            self.step(dt);
        }
    }

    fn step(&mut self, dt: f64) {
        // Rounds are only counted while something can happen.
        let round_running = !self.active.is_empty()
            && (self.is_auto_filling
                || self.is_finishing
                || self.active.iter().any(|&id| !self.is_idle(id)));

        self.targeted.clear();
        for &id in &self.active {
            let a = &self.agents[id as usize];
            if a.state != AgentState::Contracted {
                self.targeted.insert(a.target);
            }
            if let Some(planned) = a.planned {
                self.targeted.insert(planned);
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
        self.start_pointed_expansions();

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

        if round_running {
            self.round_timer += dt;
            // Small tolerance so steps of exactly one round close it.
            while self.round_timer >= ROUND_DURATION - 1e-9 {
                self.round_timer = (self.round_timer - ROUND_DURATION).max(0.0);
                self.finish_round();
            }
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
            if a.planned.is_some() {
                assert_eq!(a.state, AgentState::Contracted, "agent {id} has a stale plan");
            }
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

    #[test]
    fn expansion_wave_starts_at_the_pushed_particle() {
        let mut sim = Simulator::new(CavitySize::Small, 1);
        sim.cavity = HashSet::from([(0, 4, 4), (1, 4, 4), (2, 4, 4), (3, 4, 4)]);
        let first = sim.create_agent_at((0, 4, 4));
        sim.create_agent_at((1, 4, 4));
        sim.create_agent_at((2, 4, 4));

        assert_eq!(sim.try_push(first), PushResult::Success);
        // Only the pushed particle expands; the others wait to be pointed.
        assert_eq!(sim.agents[0].state, AgentState::Expanding);
        assert_eq!(sim.agents[0].target, (1, 4, 4));
        assert_eq!(sim.agents[1].state, AgentState::Contracted);
        assert_eq!(sim.agents[1].planned, Some((2, 4, 4)));
        assert_eq!(sim.agents[2].state, AgentState::Contracted);
        assert_eq!(sim.agents[2].planned, Some((3, 4, 4)));
        assert!(sim.targeted.contains(&(3, 4, 4)), "free end not reserved");

        // Record the step at which each particle starts expanding / arrives.
        let mut started = [Some(0), None, None];
        let mut arrived = [None; 3];
        for step in 1..200 {
            sim.update(0.05);
            for i in 0..3 {
                let a = &sim.agents[i];
                if started[i].is_none() && a.is_expanded() {
                    // Nobody expands unless the particle behind is expanded toward it.
                    let behind = &sim.agents[i - 1];
                    assert_eq!(behind.state, AgentState::Waiting);
                    assert_eq!(behind.target, a.pos);
                    started[i] = Some(step);
                }
                if arrived[i].is_none() && started[i].is_some() && a.is_idle() {
                    arrived[i] = Some(step);
                }
            }
            sim.assert_invariants();
        }
        // Expansions run outward from the pushed particle...
        assert!(started[0] < started[1] && started[1] < started[2], "{started:?}");
        // ...and contractions run back from the free end.
        assert!(arrived[2] < arrived[1] && arrived[1] < arrived[0], "{arrived:?}");
        assert!(arrived[2].is_some());
        assert_eq!(sim.agents[0].pos, (1, 4, 4));
        assert_eq!(sim.agents[1].pos, (2, 4, 4));
        assert_eq!(sim.agents[2].pos, (3, 4, 4));
    }

    #[test]
    fn blocked_push_chain_does_not_start_partial_expansions() {
        let mut sim = Simulator::new(CavitySize::Small, 1);
        sim.cavity = HashSet::from([(0, 4, 4), (1, 4, 4)]);
        let first = sim.create_agent_at((0, 4, 4));
        sim.create_agent_at((1, 4, 4));

        assert_eq!(sim.try_push(first), PushResult::Trapped);
        assert!(sim.agents.iter().all(|agent| agent.is_idle()));
        assert!(sim.targeted.is_empty());
    }

    /// Across a whole fill, a particle may only start expanding if it is the
    /// one under a funnel or another particle is expanded toward its node.
    #[test]
    fn no_particle_expands_without_being_pointed() {
        let mut sim = Simulator::new(CavitySize::Small, 3);
        let node = good_funnel_node(&sim);
        let funnel = sim.structure[node].cell();
        let spawn = (funnel.0, funnel.1 + 1, funnel.2);
        assert!(sim.place_funnel_at_structure_node(node).is_some());
        sim.set_auto_fill(true);

        let mut was_expanded: Vec<bool> = Vec::new();
        let mut checked = 0;
        for _ in 0..400_000 {
            sim.update(0.1);
            was_expanded.resize(sim.agents.len(), false);
            for a in &sim.agents {
                let now = a.is_expanded();
                if now && !was_expanded[a.id as usize] && a.source != spawn {
                    let pointed = sim.agents.iter().any(|b| {
                        b.id != a.id && b.is_expanded() && b.target == a.source
                    });
                    assert!(pointed, "agent {} expanded from {:?} unpushed", a.id, a.source);
                    checked += 1;
                }
                was_expanded[a.id as usize] = now;
            }
            if sim.is_simulation_complete() {
                break;
            }
        }
        assert!(sim.is_simulation_complete(), "never finished");
        assert!(checked > 20, "only {checked} pushed expansions seen");
    }

    #[test]
    fn round_status_counts_expansions_and_contractions() {
        let mut sim = Simulator::new(CavitySize::Small, 1);
        sim.cavity = HashSet::from([(0, 4, 4), (1, 4, 4)]);
        let id = sim.create_agent_at((0, 4, 4));
        sim.begin_expansion(id, (1, 4, 4));

        // One round is exactly the time one action takes.
        sim.update(ROUND_DURATION);
        let r = sim.last_round();
        assert_eq!(sim.round_number(), 1);
        assert_eq!((r.number, r.expanded, r.contracted), (1, 1, 0));
        assert_eq!((r.expanded_now, r.contracted_now), (1, 0));
        assert_eq!(sim.state_counts(), [0, 0, 0, 0, 1, 0]);

        sim.update(ROUND_DURATION);
        let r = sim.last_round();
        assert_eq!((r.number, r.expanded, r.contracted), (2, 0, 1));
        assert_eq!((r.expanded_now, r.contracted_now), (0, 1));
        assert_eq!(sim.state_counts(), [1, 0, 0, 0, 0, 0]);

        // Nothing left to do: rounds stop being counted.
        sim.update(ROUND_DURATION);
        assert_eq!(sim.round_number(), 2);
    }

    #[test]
    fn high_speed_frames_do_not_skip_rounds() {
        let mut sim = Simulator::new(CavitySize::Small, 1);
        sim.cavity = HashSet::from([(0, 4, 4), (1, 4, 4)]);
        let id = sim.create_agent_at((0, 4, 4));
        sim.begin_expansion(id, (1, 4, 4));
        sim.set_speed(2.0);
        sim.update(ROUND_DURATION); // two rounds in one frame
        assert_eq!(sim.round_number(), 2);
        assert_eq!(sim.agents[0].pos, (1, 4, 4));
        assert!(sim.agents[0].is_idle());
    }
}
