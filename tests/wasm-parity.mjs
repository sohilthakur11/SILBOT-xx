// Native (CLI) vs WebAssembly parity for the planar model.
// Runs the same configuration, options and seed through `silbot run --json`
// and through PlanarEngine in wasm, and requires identical final status.
//
//   cargo build --release --manifest-path rust/Cargo.toml   (builds the CLI)
//   ./build.sh                                              (builds web/pkg)
//   node tests/wasm-parity.mjs
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const cli = path.join(root, 'rust/target/release/silbot' + (process.platform === 'win32' ? '.exe' : ''));
const { default: init, PlanarEngine } = await import(path.join(root, 'web/pkg/silbot_core.js'));
await init({ module_or_path: fs.readFileSync(path.join(root, 'web/pkg/silbot_core_bg.wasm')) });

const specs = ['ring6', 'hex2-hole1', 'hex3-hole7', 'annulus', 'two-holes', 'hex2', 'random:60,6,1'];
const variants = [
  { algo: 'chle', sched: 'async', contract: 'any-empty', delay: 0 },
  { algo: 'chle', sched: 'seq', contract: 'in-only', delay: 0 },
  { algo: 'chle', sched: 'async', contract: 'any-empty', delay: 3 },
];
let pass = 0, fail = 0;
for (const spec of specs) {
  for (const v of variants) {
    for (const seed of [1, 7]) {
      let native;
      try {
        native = execFileSync(cli, ['run', spec, '--json', '--algo', v.algo, '--sched', v.sched,
          '--contract', v.contract, '--delay', String(v.delay), '--seed', String(seed)]).toString().trim();
      } catch (e) {
        native = e.stdout.toString().trim(); // exit code 1 = run did not succeed; output is still valid
      }
      const eng = new PlanarEngine(spec, v.algo, v.sched, seed, 'occupied', v.contract, v.delay);
      while (eng.step_many(100000) > 0) { /* run to the end */ }
      const wasm = eng.status_json();
      eng.free();
      if (wasm === native) pass++;
      else {
        fail++;
        console.log(`MISMATCH ${spec} ${JSON.stringify(v)} seed ${seed}\n native ${native}\n wasm   ${wasm}`);
      }
    }
  }
}
console.log(`native/wasm parity: ${pass}/${pass + fail} identical`);
process.exit(fail ? 1 : 0);
