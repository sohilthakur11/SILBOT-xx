/* tslint:disable */
/* eslint-disable */
/**
 * Presets as JSON: [{"name":..,"description":..}, ...]
 */
export function planar_presets(): string;
export class PlanarEngine {
  free(): void;
  hole_nodes(): Int32Array;
  semi_nodes(): Int32Array;
  /**
   * Current particle nodes as ASCII art (paste back in as a configuration).
   */
  initial_art(): string;
  is_finished(): boolean;
  particle_at(q: number, r: number): number;
  status_json(): string;
  /**
   * Everything particle `i` senses and decides, for the inspector.
   */
  inspect_json(i: number): string;
  initial_nodes(): Int32Array;
  particle_count(): number;
  last_event_json(): string;
  /**
   * The most recently ended round: its moves and the configuration when it
   * ended ("null" before the first round ends).
   */
  last_round_json(): string;
  /**
   * spec: preset | random:N,H,SEED | ASCII art | "q,r q,r ...".
   * algo: chle|lesc · sched: async|seq · walls: occupied|contracted ·
   * contract: any-empty|in-only · delay: async Act deferral (0 = none).
   */
  constructor(spec_text: string, algo: string, sched: string, seed: number, walls: string, contract: string, delay: number);
  /**
   * Replay: rebuild from the start and advance to event index `target`.
   * Runs are deterministic from the seed, so this reproduces the same history.
   */
  seek(target: number): void;
  /**
   * One scheduler event (a Look or an Act). False once finished.
   */
  step(): boolean;
  reset(): void;
  events(): number;
  rounds(): number;
  /**
   * Per particle: [q, r, expDir|-1, pendingKind (0 none, 1 expand, 2 contract), pendingDir|-1].
   */
  snapshot(): Int32Array;
  /**
   * Up to `n` events; returns how many happened.
   */
  step_many(n: number): number;
}
export class SilbotEngine {
  free(): void;
  active_ids(): Uint32Array;
  /**
   * New log lines, joined by '\n' (empty string if none).
   */
  drain_logs(): string;
  /**
   * The last completed round: [round number, particles that expanded in
   * it, particles that contracted in it, expanded particles at its end,
   * contracted particles at its end].
   */
  last_round(): Uint32Array;
  wall_color(): number;
  agent_color(id: number): number;
  agent_count(): number;
  block_depth(): number;
  block_width(): number;
  block_height(): number;
  funnel_count(): number;
  /**
   * Number of completed rounds. A round lasts as long as one expansion or
   * contraction, so every particle can act once in it.
   */
  round_number(): number;
  /**
   * State counts ordered as contracted, expanding, waiting,
   * finishing expansion, contracting, and solidified.
   */
  state_counts(): Uint32Array;
  /**
   * Ids of agents created since the last call (create a mesh for each).
   */
  drain_spawned(): Uint32Array;
  set_auto_fill(on: boolean): void;
  sphere_radius(): number;
  remove_funnels(): void;
  /**
   * One agent's transform: [px,py,pz, qx,qy,qz,qw, sx,sy,sz].
   */
  agent_transform(id: number): Float32Array;
  is_auto_filling(): boolean;
  structure_count(): number;
  background_color(dark: boolean): number;
  /**
   * Ids of agents that turned solid since the last call.
   */
  drain_solidified(): Uint32Array;
  solidified_count(): number;
  /**
   * 0xRRGGBB colour per node, same order as positions.
   */
  structure_colors(): Uint32Array;
  /**
   * 10 floats per active agent, same order as `active_ids()`.
   */
  active_transforms(): Float32Array;
  /**
   * World positions, 3 floats per node, in InstancedMesh instance order.
   */
  structure_positions(): Float32Array;
  is_simulation_complete(): boolean;
  /**
   * Returns the funnel's world position [x, y, z], or an empty array if
   * the node is not on top or the column already has a funnel.
   */
  place_funnel_at_structure_node(index: number): Float32Array;
  /**
   * `size`: "big" or "small". `seed`: any number (e.g. from Math.random()).
   */
  constructor(size: string, seed: number);
  update(dt: number): void;
  set_speed(speed: number): void;
  size_name(): string;
}

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
  readonly memory: WebAssembly.Memory;
  readonly __wbg_planarengine_free: (a: number, b: number) => void;
  readonly __wbg_silbotengine_free: (a: number, b: number) => void;
  readonly planar_presets: () => [number, number];
  readonly planarengine_events: (a: number) => number;
  readonly planarengine_hole_nodes: (a: number) => [number, number];
  readonly planarengine_initial_art: (a: number) => [number, number];
  readonly planarengine_initial_nodes: (a: number) => [number, number];
  readonly planarengine_inspect_json: (a: number, b: number) => [number, number];
  readonly planarengine_is_finished: (a: number) => number;
  readonly planarengine_last_event_json: (a: number) => [number, number];
  readonly planarengine_last_round_json: (a: number) => [number, number];
  readonly planarengine_new: (a: number, b: number, c: number, d: number, e: number, f: number, g: number, h: number, i: number, j: number, k: number, l: number) => [number, number, number];
  readonly planarengine_particle_at: (a: number, b: number, c: number) => number;
  readonly planarengine_particle_count: (a: number) => number;
  readonly planarengine_reset: (a: number) => void;
  readonly planarengine_rounds: (a: number) => number;
  readonly planarengine_seek: (a: number, b: number) => void;
  readonly planarengine_semi_nodes: (a: number) => [number, number];
  readonly planarengine_snapshot: (a: number) => [number, number];
  readonly planarengine_status_json: (a: number) => [number, number];
  readonly planarengine_step: (a: number) => number;
  readonly planarengine_step_many: (a: number, b: number) => number;
  readonly silbotengine_active_ids: (a: number) => [number, number];
  readonly silbotengine_active_transforms: (a: number) => [number, number];
  readonly silbotengine_agent_color: (a: number, b: number) => number;
  readonly silbotengine_agent_count: (a: number) => number;
  readonly silbotengine_agent_transform: (a: number, b: number) => [number, number];
  readonly silbotengine_background_color: (a: number, b: number) => number;
  readonly silbotengine_block_depth: (a: number) => number;
  readonly silbotengine_block_height: (a: number) => number;
  readonly silbotengine_block_width: (a: number) => number;
  readonly silbotengine_drain_logs: (a: number) => [number, number];
  readonly silbotengine_drain_solidified: (a: number) => [number, number];
  readonly silbotengine_drain_spawned: (a: number) => [number, number];
  readonly silbotengine_funnel_count: (a: number) => number;
  readonly silbotengine_is_auto_filling: (a: number) => number;
  readonly silbotengine_is_simulation_complete: (a: number) => number;
  readonly silbotengine_last_round: (a: number) => [number, number];
  readonly silbotengine_new: (a: number, b: number, c: number) => number;
  readonly silbotengine_place_funnel_at_structure_node: (a: number, b: number) => [number, number];
  readonly silbotengine_remove_funnels: (a: number) => void;
  readonly silbotengine_round_number: (a: number) => number;
  readonly silbotengine_set_auto_fill: (a: number, b: number) => void;
  readonly silbotengine_set_speed: (a: number, b: number) => void;
  readonly silbotengine_size_name: (a: number) => [number, number];
  readonly silbotengine_solidified_count: (a: number) => number;
  readonly silbotengine_sphere_radius: (a: number) => number;
  readonly silbotengine_state_counts: (a: number) => [number, number];
  readonly silbotengine_structure_colors: (a: number) => [number, number];
  readonly silbotengine_structure_count: (a: number) => number;
  readonly silbotengine_structure_positions: (a: number) => [number, number];
  readonly silbotengine_update: (a: number, b: number) => void;
  readonly silbotengine_wall_color: (a: number) => number;
  readonly __wbindgen_export_0: WebAssembly.Table;
  readonly __wbindgen_free: (a: number, b: number, c: number) => void;
  readonly __wbindgen_malloc: (a: number, b: number) => number;
  readonly __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
  readonly __externref_table_dealloc: (a: number) => void;
  readonly __wbindgen_start: () => void;
}

export type SyncInitInput = BufferSource | WebAssembly.Module;
/**
* Instantiates the given `module`, which can either be bytes or
* a precompiled `WebAssembly.Module`.
*
* @param {{ module: SyncInitInput }} module - Passing `SyncInitInput` directly is deprecated.
*
* @returns {InitOutput}
*/
export function initSync(module: { module: SyncInitInput } | SyncInitInput): InitOutput;

/**
* If `module_or_path` is {RequestInfo} or {URL}, makes a request and
* for everything else, calls `WebAssembly.instantiate` directly.
*
* @param {{ module_or_path: InitInput | Promise<InitInput> }} module_or_path - Passing `InitInput` directly is deprecated.
*
* @returns {Promise<InitOutput>}
*/
export default function __wbg_init (module_or_path?: { module_or_path: InitInput | Promise<InitInput> } | InitInput | Promise<InitInput>): Promise<InitOutput>;
