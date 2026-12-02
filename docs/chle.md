# O3 · SILBOT — CHLE in the paper's planar model

**Assignment** (PRIUS task list, O3): implement CHLE, Algorithm 2 of
G. D'Angelo, M. D'Emidio, S. Das, A. Navarra, G. Prencipe,
*Leader Election and Compaction for Asynchronous Silent Programmable Matter*,
AAMAS 2020, pp. 276–284
([PDF](https://www.ifaamas.org/Proceedings/aamas2020/pdfs/p276.pdf)),
in the paper's planar model, as Rust/Wasm, then CLI, then web.

**Version used:** the AAMAS 2020 proceedings paper. The IEEE Access extended
version (doi:10.1109/ACCESS.2020.3038174) has **not** been checked yet; it
may contain a full proof of Theorem 5.1 and corrected rules (see section 6).

**Model boundary.** This is a separate mode (`planar.html`, `silbot` CLI,
`silbot_core::planar`). The 3D gravity-driven cavity demo (`index.html`)
does **not** implement CHLE and does not claim to.

**Status against the task list**

| Task list item | Where |
|---|---|
| ☑ First exercise: small configuration with one hole, each particle's observation and eligible move, a legal step by hand | Section 3 (`ring6`); `silbot show ring6`; tests `ring6_initial_observations_match_hand_trace`, `ring6_first_step_is_legal` |
| ☑ Stage 1, Rust/Wasm: lattice/occupancy primitives, CHLE's local rules, asynchronous event schedule | `planar/lattice.rs`, `view.rs`, `oracle.rs`, `rules.rs`, `sim.rs`; `PlanarEngine` in `wasm.rs` |
| ☑ Stage 1 tests: legal moves, collisions, connectivity, hole elimination | `every_move_is_legal_on_all_presets`, `same_edge_expansion_conflict`, `contraction_conflict_on_shared_target`, `connectivity_never_breaks_in_any_tested_run`, `invariant_checker_catches_a_disconnecting_move`, `small_hole_presets_always_succeed` |
| ☑ Stage 1: reconcile PR #2 before using its movement changes | Section 7 |
| ☑ Stage 2, CLI: initial configuration, mode, schedule seed, step limit; export particle events and compaction status | `silbot run SPEC --algo --sched --seed --max-steps --max-rounds`; `--trace` (events + per-round status + final status), `--rounds` (CSV), `--progress`, `--json` |
| ☑ Stage 3, web: planar paper-model view, local-neighbourhood inspection, replay, assumptions labelled separately from the 3D mode | `web/planar.html` (inspector, replay slider, last-event and per-round status, assumptions list); `index.html` links to it and says it does not run CHLE |

---

## 1. Model assumptions and how they are implemented

| Paper (Section 2 / Def. 4.2) | Implementation |
|---|---|
| Infinite triangular lattice, 6 neighbours per node | Axial coordinates `(q, r)`, `planar/lattice.rs`. Directions `d0..d5` = `(1,0) (1,-1) (0,-1) (-1,0) (-1,1) (0,1)`. |
| Particle is contracted (one node) or expanded (one node + one adjacent edge); no other memory | `Particle { node, exp: Option<dir> }`. No other state is used by the rules. |
| 2-hop vision; a node is seen as empty, contracted or expanded | `View`: the 19 nodes within distance 2, labelled `Cont / Exp / In / Out`. Rules receive only this. |
| Exterior awareness: an empty node is `in` (hole) or `out` (exterior) | Global flood fill from outside the bounding box (`oracle.rs`), standing in for the paper's local sensing. Particles only read labels inside their own view. |
| No chirality, no common orientation | Each particle gets a seeded random rotation (0–300°) and reflection. Decisions are computed in the local frame and mapped back. Where the pseudocode leaves a choice open ("expand along (p,q)" with two candidates), the particle takes the first candidate in its own frame, so the choice is arbitrary but deterministic. |
| Fully asynchronous, non-atomic Look / Compute / Move | `--sched async`: Look (sense + decide) and Act are separate scheduler events; others may move in between, so Acts can use stale views. `--delay K` defers each Act with probability K/(K+1) for longer staleness. `--sched seq` makes Look+Act atomic. |
| Expansion is a commitment; next activation contracts into the target if it is empty | Committed actions are executed as decided. An expanded particle contracts only if its target node is empty when it acts; otherwise it stays expanded. |
| Two particles expanding on the same edge: exactly one succeeds | The second expansion on an edge already taken by the opposite particle is rejected (`expand-blocked` event). |
| Two expanded particles, one free target node: exactly one contracts | Whoever acts first contracts; the other stays expanded (`contract-blocked`). |
| Round: every particle activated and finished at least once | Counted exactly that way. Scheduling is fair: each pass activates every particle once, in a seeded random order. |
| Leader: contracted, at most two other contracted adjacent particles also adjacent to it (Π) | Final check: 1–3 contracted particles, mutually adjacent, no hole nodes. |

Moves (events) and rounds are reported separately from wall-clock time.

## 2. Rule-to-code checklist

All rules are in `rust/crates/silbot-core/src/planar/rules.rs` and are pure
functions of the 2-hop view.

| Pseudocode | Code |
|---|---|
| Alg. 1 line 1: contracted, G(N1(p)) connected, G(N1 ∪ N2 ∪ {p}) ∉ Π | `lesc()`, `ring_connected()`, `visible_team_in_pi()` |
| Alg. 1 lines 2–3: N1(p) = {q} or {q,r} → expand toward q | `Rule::LescL3` |
| Alg. 1 lines 4–7: three neighbours, q central; \|N1(r)\|>2, \|N1(q)\|>3, \|N1(s)\|>2 | `Rule::LescL7`, `View::cont_degree()` |
| Alg. 2 line 1: contracted, G(N1(p,ic)) connected, G(N1(p,c) ∪ N2(p) ∪ {p}) ∉ Π | `chle()` |
| Alg. 2 lines 2–3: N1(p,ic) = {q} | `Rule::ChleL3` |
| Alg. 2 line 5: two neighbours, one is `in` → toward it | `Rule::ChleL5` |
| Alg. 2 line 6: two contracted neighbours → toward either | `Rule::ChleL6` |
| Alg. 2 lines 8–10: three neighbours including an `in` node → toward it | `Rule::ChleL10` (flags the case "more than one `in`", which line 9 assumes impossible) |
| Alg. 2 line 11: three contracted neighbours + degree test → toward central q | `Rule::ChleL11` |
| Section 2 movement: expanded particle contracts into an empty target | `Rule::Contract` (`analyse_expanded()`) |

"G(N1) connected" uses the fact that a node's six neighbours form a cycle:
a subset induces a connected subgraph exactly when it is one contiguous arc.

## 3. Hand-worked example (first exercise): `ring6`

Six particles around one empty node. Reproduce with `silbot show ring6`.

```
 . o o .          o contracted, * hole node (in), . exterior (out)
. o * o .
 . o o .
```

The hole is `(0,0)`. Every particle has exactly the same kind of view
(neighbours listed in global direction order d0..d5):

| p | node | d0 d1 d2 d3 d4 d5 | N1(p,ic) | connected | in Π | eligible move |
|---|---|---|---|---|---|---|
| 0 | (-1,0) | I C O O O C | 3 | yes | no | expand d0 → (0,0), line 10 |
| 1 | (-1,1) | C I C O O O | 3 | yes | no | expand d1 → (0,0), line 10 |
| 2 | (0,-1) | C O O O C I | 3 | yes | no | expand d5 → (0,0), line 10 |
| 3 | (0,1) | O C I C O O | 3 | yes | no | expand d2 → (0,0), line 10 |
| 4 | (1,-1) | O O O C I C | 3 | yes | no | expand d4 → (0,0), line 10 |
| 5 | (1,0) | O O C I C O | 3 | yes | no | expand d3 → (0,0), line 10 |

Why line 10: N1(p,ic) is {ring neighbour, hole, ring neighbour}, a contiguous
arc of three with the hole in the middle; line 1 passes because p sees all
six ring particles within two hops (so the visible contracted set is not in
Π); lines 8–10 send p toward the `in` node. No particle is expanded, so no
contraction is eligible.

**A legal step** (`silbot run ring6 --sched seq --seed 1 --trace t.json`):

1. Event 0–1: particle 2 at (0,-1) looks, takes line 10 and expands along d5.
   It still occupies (0,-1); node (0,0) is now *semi-occupied* (empty, with an
   expanded particle's edge in it). (0,0) is still a hole node, the set of
   occupied + semi-occupied nodes is still connected, nothing else moved.
2. Event 2–3: particle 3 at (0,1) now sees particle 2 as `E`, but its own arc
   {(1,0) C, (0,0) I, (-1,1) C} is unchanged → line 10 again.
3. Event 4–5: particle 1 at (-1,1): its neighbour (0,1) is now expanded, so
   N1(p,ic) = {(0,0) I, (-1,0) C} → line 5, toward the hole.
4. The next activation of an expanded particle whose target is still empty
   contracts it into (0,0); the others pointing at (0,0) stay expanded
   (target occupied). The run ends with 2 adjacent leaders and no hole.

Tests: `ring6_initial_observations_match_hand_trace`, `ring6_first_step_is_legal`.

## 4. Interpretation choices (open points to agree with the professor)

1. **What bounds a hole** (`--walls`). Default `occupied`: any particle's node.
   With `contracted`, a hole "leaks" through expanded particles' nodes and is
   relabelled `out` after the first expansion, so CHLE stops filling it
   (`walls_contracted_relabels_holes`; annulus: 0/100 successes).
2. **When an expanded particle may contract** (`--contract`). Default
   `any-empty`, the literal Section 2 wording. `in-only` lets it contract only
   into a hole node. `in-only` succeeds more often on larger holes (table
   below), but it is not what the paper says.
3. **The Π test in line 1** is applied to the visible set
   N1(p,c) ∪ N2(p) ∪ {p} only, as printed: `in` nodes are not part of it.
   Deviation A below follows directly from this.
4. **Tie-breaking** where the pseudocode says "expand toward q" with several
   candidates: first candidate in the particle's own (random) frame.

## 5. Results

Success = run settles (no enabled particle, nothing pending), no hole nodes,
1–3 mutually adjacent contracted particles, and the occupied + semi-occupied
set stayed connected after every move. Seeds 1..100 (random shapes 1..30),
default `--walls occupied`.

| Start shape | async, any-empty | async, in-only | seq, any-empty | seq, in-only |
|---|---|---|---|---|
| ring6 (6 particles) | 100/100 | 100/100 | 100/100 | 100/100 |
| hex2-hole1 (18) | 100/100 | 100/100 | 100/100 | 100/100 |
| two-holes (33) | 100/100 | 100/100 | 96/100 | 100/100 |
| hex3-hole7 (30) | 98/100 | 100/100 | 86/100 | 97/100 |
| annulus (42) | 18/100 | 71/100 | 49/100 | 58/100 |
| random:60,6,1 | 8/30 | 15/30 | 26/30 | 30/30 |
| random:150,15,2 | 0/30 | 0/30 | 6/30 | 10/30 |
| random:300,30,3 | 0/30 | 0/30 | 0/30 | 4/30 |

Simply connected shapes (line5, hex2, triangle4) succeed in every run with
both LESC and CHLE, and CHLE produces the same event sequence as LESC on
them, as Section 5 states. Adversarial delay changes little (annulus,
async any-empty: 18, 20, 21 successes for delay 0, 3, 10), so the failures
are not a timing artefact.

**Connectivity.** No run broke the occupied + semi-occupied connectivity
invariant: about 1,400 runs across presets, random shapes, both schedulers,
both contract rules and delays up to 10. The checker is itself tested on a
deliberately disconnecting move.

## 6. Deviations from Theorem 5.1 (to discuss)

Each is a fixture in `planar/tests.rs`, so any change to the rules shows up.

**A. A hole left next to the leaders** — `silbot run hex3-hole7 --sched seq --seed 42 --final`.
Three mutually adjacent contracted particles sit beside the last hole node.
Each sees exactly those three contracted particles within two hops, so line 1's
Π test says "done" and it stops. Every other neighbour of the hole is already
expanded toward an occupied node and committed. No particle is enabled, yet
the configuration is not simply connected, which contradicts property P1
("every vertex not in Π has an outgoing expansion edge").

**B. Isolated leaders** — `silbot run annulus --seed 4 --final`.
Compaction succeeds, but three contracted particles remain far apart. A
particle that contracts into a hole node is usually surrounded only by
expanded particles, so it sees no other contracted particle within two hops
and considers itself a complete leader team. This can happen in several
places at once.

**C. Livelock** — `silbot run random:150,15,2 --sched seq --seed 8 --max-rounds 60`.
One particle shuttles forever between two nodes of a pocket: contracting into
the `in` node encloses the node it just left, which becomes `in`, and line 5
sends it back. This contradicts property P3 (the configuration graph H is
acyclic): the termination bound assumes each contraction removes an `in` node,
but here each contraction also creates one.

**Line 9 assumption.** The paper says a particle with a connected three-node
N1(p,ic) cannot have two `in` neighbours. Reachable configurations with two
were observed (e.g. 4 times in `hex3-hole7 --sched seq --seed 42`); the code
takes the first one and counts the case (`line9_anomalies`).

Possible explanations to check against the IEEE Access version: a different
Π test in line 1 (e.g. including `in` nodes), a different notion of hole
boundary for expanded particles, or extra rules omitted from the conference
version.

## 7. PR #2 reconciliation

The uploaded files equal PR #2's head (`sohilthakur11/SILBOT-xx` `6bf151b`),
so the 3D Rust port already contains PR #2. Its "no gravity" upward moves were
introduced in `ec5caae` and removed again in `6bf151b`; the head moves particles
down and sideways only. CHLE is an independent mode and takes nothing from
PR #2's movement code.

Since then, the 3D push chain has been made consistent with the expansion /
contraction semantics used here: a route is searched first (with
backtracking, nothing moves yet), then only the pushed particle expands, and
each next particle expands only once the particle behind it is fully
expanded toward its node. Previously the whole chain started in the same
frame, so particles in the middle expanded with nothing expanded toward
them. The 3D demo also reports rounds (one action per particle per round)
and how many particles expanded and contracted in each. Tests:
`expansion_wave_starts_at_the_pushed_particle`,
`no_particle_expands_without_being_pointed` (whole fill),
`round_status_counts_expansions_and_contractions`.

## 8. Reproducing

```sh
cd rust
cargo test --release                       # 46 tests (3D + planar)
cargo build --release                      # builds the `silbot` CLI
./target/release/silbot presets
./target/release/silbot show ring6         # every particle's view and eligible move
./target/release/silbot run ring6 --sched seq --seed 1 --progress --final
./target/release/silbot run annulus --seed 4 --final --trace annulus4.json --rounds annulus4.csv
./target/release/silbot run annulus --max-steps 500    # step limit
./target/release/silbot sweep hex3-hole7 --seeds 1..100 --sched seq
cd .. && ./build.sh                        # web/pkg (Wasm)
node tests/wasm-parity.mjs                 # native vs Wasm: 42/42 identical
cd web && python3 -m http.server 8000      # open /planar.html
```

Trace format (`--trace`): options (including `max_rounds` and `max_steps`),
direction table, initial nodes, each particle's frame, then one JSON object
per event (`look` with the decision and rule, `expand`, `expand-blocked`,
`contract`, `contract-blocked`) with event index and round, then one
compaction-status object per round (`rounds`), and the final status.

Per-round compaction status (`rounds` in the trace, `--rounds FILE` as CSV,
`--progress` on screen): round number, whether it completed, events so far,
expansions / contractions / blocked expansions / blocked contractions during
the round, and the contracted particles, expanded particles and hole nodes
when it ended. A run stopped by `--max-steps` or `--max-rounds` ends with a
row marked incomplete, so the rows always add up to the run's totals
(test `round_log_adds_up_to_the_run_totals`). The final status also counts
blocked contractions. The step limit stops after exactly N scheduler events
(`step_limit_stops_after_exactly_n_events`); verdict `step-limit`.

**Checked (2026-11-29).** `cargo test --release`: 46/46 pass. The section 5
numbers reproduce unchanged (e.g. hex3-hole7 seq 86/100, annulus async
18/100, two-holes seq 96/100) and the section 6 fixtures still hold; the
rules were not changed. In a browser (headless Edge, served over HTTP):
`planar.html` loads, runs ring6 to the same result as the CLI (18 events, 2
rounds, 2 adjacent leaders), the replay slider rewinds, the inspector shows a
particle's view and rule, and the native-vs-Wasm matrix of
`tests/wasm-parity.mjs` gives 42/42 identical statuses; `index.html` places a
funnel by shift-click, fills, and updates the round / state panel, with no
console errors.

## 9. Limitations

* Exterior awareness is a global oracle, not a model of local sensing.
* The asynchronous scheduler is a seeded fair random adversary, not an
  exhaustive search over schedules; a passing sweep is evidence, not proof.
* Leader correctness is judged on the final configuration only.
* The IEEE Access extended version has not been compared.
