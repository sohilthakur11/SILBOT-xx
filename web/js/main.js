// Entry point: load the Rust/WebAssembly core, build the three.js view, run the loop.
import init, { SilbotEngine } from '../pkg/silbot_core.js';
import { createScene } from './scene.js';
import { buildStructureMesh } from './structure.js';
import { AgentRenderer } from './agents.js';
import { setupUI } from './ui.js';

async function start() {
  await init(); // fetches pkg/silbot_core_bg.wasm

  const size = new URLSearchParams(window.location.search).get('size') === 'small' ? 'small' : 'big';
  const engine = new SilbotEngine(size, Math.floor(Math.random() * 0xffffffff));

  const container = document.getElementById('canvas-container');
  const { scene, camera, renderer, controls } = createScene(container, engine);

  const sphereGeo = new THREE.SphereGeometry(engine.sphere_radius(), 16, 16);
  const structureMesh = buildStructureMesh(scene, engine, sphereGeo);
  const agents = new AgentRenderer(scene, engine, sphereGeo);
  const ui = setupUI({ engine, scene, camera, structureMesh });

  const clock = new THREE.Clock();
  function frame() {
    requestAnimationFrame(frame);
    engine.update(clock.getDelta()); // all simulation work happens in Rust
    agents.sync();
    ui.refresh();
    controls.update();
    renderer.render(scene, camera);
  }
  frame();
}

start().catch((err) => {
  console.error(err);
  const log = document.getElementById('event-log');
  if (log) {
    log.textContent = 'Failed to load the WebAssembly core. Serve this folder over HTTP '
      + '(e.g. `python3 -m http.server`) instead of opening index.html directly. ' + err;
  }
});
