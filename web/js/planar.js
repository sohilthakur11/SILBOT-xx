// Planar paper-model view. All model logic (rules, scheduler, hole sensing,
// checks) runs in Rust/WebAssembly; this file draws and handles input.
import init, { PlanarEngine, planar_presets } from '../pkg/silbot_core.js';

const SQ3_2 = Math.sqrt(3) / 2;
const DIRS = [[1, 0], [1, -1], [0, -1], [-1, 0], [-1, 1], [0, 1]];
const $ = (id) => document.getElementById(id);

const ui = {
  canvas: $('lattice'), spec: $('sel-spec'), randomOpts: $('random-opts'), custom: $('custom-spec'),
  rndN: $('rnd-n'), rndH: $('rnd-h'), rndS: $('rnd-s'), algo: $('sel-algo'), sched: $('sel-sched'),
  seed: $('in-seed'), delay: $('in-delay'), walls: $('sel-walls'), contract: $('sel-contract'),
  apply: $('btn-apply'), edit: $('btn-edit'), copy: $('btn-copy'), msg: $('msg'),
  step: $('btn-step'), play: $('btn-play'), end: $('btn-end'), speed: $('speed'), replay: $('replay'),
  status: $('status'), verdict: $('verdict'), theme: $('btn-theme'),
  inspBody: $('insp-body'), inspCanvas: $('insp-canvas'), inspFacts: $('insp-facts'),
};

let engine = null;
let mode = 'idle';          // 'idle' | 'play' | 'fast'
let editing = false;
let selected = -1;
let furthest = 0;           // furthest event reached, for the replay slider
let view = { scale: 30, ox: 0, oy: 0 };
let colors = {};

// ------------------------------------------------------------ geometry

const toWorld = (q, r) => [q + r / 2, r * SQ3_2];
const toScreen = (q, r) => { const [x, y] = toWorld(q, r); return [x * view.scale + view.ox, y * view.scale + view.oy]; };

function fromScreen(px, py) {
  const x = (px - view.ox) / view.scale, y = (py - view.oy) / view.scale;
  const r = y / SQ3_2, q = x - r / 2, s = -q - r;
  let rq = Math.round(q), rr = Math.round(r), rs = Math.round(s);
  const dq = Math.abs(rq - q), dr = Math.abs(rr - r), ds = Math.abs(rs - s);
  if (dq > dr && dq > ds) rq = -rr - rs; else if (dr > ds) rr = -rq - rs;
  return [rq, rr];
}

function pairs(flat) {
  const out = [];
  for (let i = 0; i < flat.length; i += 2) out.push([flat[i], flat[i + 1]]);
  return out;
}

function fitView() {
  const nodes = pairs(engine.initial_nodes());
  const pts = nodes.map(([q, r]) => toWorld(q, r));
  const xs = pts.map((p) => p[0]), ys = pts.map((p) => p[1]);
  const pad = 2;
  const minX = Math.min(...xs) - pad, maxX = Math.max(...xs) + pad;
  const minY = Math.min(...ys) - pad, maxY = Math.max(...ys) + pad;
  const { width, height } = ui.canvas.getBoundingClientRect();
  view.scale = Math.min(width / (maxX - minX), height / (maxY - minY), 60);
  view.ox = (width - (maxX + minX) * view.scale) / 2;
  view.oy = (height - (maxY + minY) * view.scale) / 2;
  view.box = { minX, maxX, minY, maxY };
}

function sizeCanvas() {
  const dpr = window.devicePixelRatio || 1;
  const { width, height } = ui.canvas.getBoundingClientRect();
  ui.canvas.width = Math.round(width * dpr);
  ui.canvas.height = Math.round(height * dpr);
  ui.canvas.getContext('2d').setTransform(dpr, 0, 0, dpr, 0, 0);
}

function readColors() {
  const cs = getComputedStyle(document.body);
  for (const k of ['cont', 'exp', 'hole', 'hole-edge', 'lead', 'node', 'select']) colors[k] = cs.getPropertyValue(`--p-${k}`).trim();
  colors.text = cs.getPropertyValue('--text-main').trim();
  colors.muted = cs.getPropertyValue('--text-muted').trim();
}

// ------------------------------------------------------------ drawing

function render() {
  if (!engine) return;
  const ctx = ui.canvas.getContext('2d');
  const { width, height } = ui.canvas.getBoundingClientRect();
  ctx.clearRect(0, 0, width, height);
  const s = view.scale, R = s * 0.36;

  // lattice nodes in the frame
  ctx.fillStyle = colors.node;
  const xMin = -view.ox / s, xMax = (width - view.ox) / s;
  const rMin = Math.floor(-view.oy / s / SQ3_2) - 1, rMax = Math.ceil((height - view.oy) / s / SQ3_2) + 1;
  const dot = Math.max(1.2, s * 0.05);
  for (let r = rMin; r <= rMax; r++) {
    for (let q = Math.floor(xMin - r / 2) - 1; q <= Math.ceil(xMax - r / 2) + 1; q++) {
      const [x, y] = toScreen(q, r);
      ctx.beginPath(); ctx.arc(x, y, dot, 0, 2 * Math.PI); ctx.fill();
    }
  }

  // hole nodes
  for (const [q, r] of pairs(engine.hole_nodes())) {
    const [x, y] = toScreen(q, r);
    hexPath(ctx, x, y, s * 0.55);
    ctx.fillStyle = colors.hole; ctx.fill();
    ctx.strokeStyle = colors['hole-edge']; ctx.lineWidth = 1; ctx.stroke();
  }
  // semi-occupied nodes
  ctx.setLineDash([3, 3]);
  for (const [q, r] of pairs(engine.semi_nodes())) {
    const [x, y] = toScreen(q, r);
    ctx.beginPath(); ctx.arc(x, y, R, 0, 2 * Math.PI);
    ctx.strokeStyle = colors.exp; ctx.lineWidth = 1.5; ctx.stroke();
  }
  ctx.setLineDash([]);

  // selected particle's 2-hop view
  let insp = null;
  if (selected >= 0) {
    insp = JSON.parse(engine.inspect_json(selected));
    for (const c of insp.cells) {
      const [x, y] = toScreen(c.at[0], c.at[1]);
      hexPath(ctx, x, y, s * 0.55);
      ctx.strokeStyle = colors.select; ctx.globalAlpha = 0.35; ctx.lineWidth = 1; ctx.stroke(); ctx.globalAlpha = 1;
    }
  }

  // particles: expanded capsules first, so contracted particles (and leader rings) stay on top
  const snap = engine.snapshot();
  const finished = engine.is_finished();
  const parts = [];
  for (let i = 0; i < snap.length; i += 5) parts.push(snap.slice(i, i + 5));
  ctx.strokeStyle = colors.exp; ctx.lineCap = 'round'; ctx.lineWidth = R * 1.7;
  for (const [q, r, exp] of parts) {
    if (exp < 0) continue;
    const [x, y] = toScreen(q, r);
    const [tx, ty] = toScreen(q + DIRS[exp][0], r + DIRS[exp][1]);
    ctx.beginPath(); ctx.moveTo(x, y); ctx.lineTo(x + (tx - x) * 0.5, y + (ty - y) * 0.5); ctx.stroke();
  }
  parts.forEach(([q, r, exp], i) => {
    if (exp >= 0) return;
    const [x, y] = toScreen(q, r);
    ctx.fillStyle = colors.cont;
    ctx.beginPath(); ctx.arc(x, y, R, 0, 2 * Math.PI); ctx.fill();
    if (finished) {
      const w = Math.max(2, s * 0.09);
      ctx.strokeStyle = colors.lead; ctx.lineWidth = w;
      ctx.beginPath(); ctx.arc(x, y, R + w, 0, 2 * Math.PI); ctx.stroke();
    }
  });
  parts.forEach(([q, r, exp, pk, pd], i) => {
    const [x, y] = toScreen(q, r);
    if (pk === 1) arrow(ctx, x, y, pd, s);             // committed expansion (asynchronous)
    if (pk === 2 && exp >= 0) arrow(ctx, x, y, exp, s); // committed contraction
    if (i === selected) {
      ctx.strokeStyle = colors.select; ctx.lineWidth = 2.5;
      ctx.beginPath(); ctx.arc(x, y, R + 4, 0, 2 * Math.PI); ctx.stroke();
    }
  });
  if (insp) renderInspector(insp);
}

function hexPath(ctx, x, y, rad) {
  ctx.beginPath();
  for (let k = 0; k < 6; k++) {
    const a = Math.PI / 6 + (k * Math.PI) / 3;
    ctx[k ? 'lineTo' : 'moveTo'](x + rad * Math.cos(a), y + rad * Math.sin(a));
  }
  ctx.closePath();
}

function arrow(ctx, x, y, dir, s) {
  const [dx, dy] = toWorld(DIRS[dir][0], DIRS[dir][1]);
  const ex = x + dx * s * 0.8, ey = y + dy * s * 0.8;
  ctx.strokeStyle = colors.select; ctx.fillStyle = colors.select; ctx.lineWidth = 1.5;
  ctx.setLineDash([4, 3]);
  ctx.beginPath(); ctx.moveTo(x, y); ctx.lineTo(ex, ey); ctx.stroke();
  ctx.setLineDash([]);
  const a = Math.atan2(ey - y, ex - x), h = Math.max(5, s * 0.16);
  ctx.beginPath(); ctx.moveTo(ex, ey);
  ctx.lineTo(ex - h * Math.cos(a - 0.45), ey - h * Math.sin(a - 0.45));
  ctx.lineTo(ex - h * Math.cos(a + 0.45), ey - h * Math.sin(a + 0.45));
  ctx.closePath(); ctx.fill();
}

// ------------------------------------------------------------ inspector

const LABEL = { C: 'contracted', E: 'expanded', I: 'hole (in)', O: 'exterior (out)' };

function renderInspector(d) {
  ui.inspBody.hidden = false;
  const c = ui.inspCanvas, ctx = c.getContext('2d');
  ctx.clearRect(0, 0, c.width, c.height);
  const s = 34, cx = c.width / 2, cy = c.height / 2;
  const at = (q, r) => { const [x, y] = toWorld(q - d.node[0], r - d.node[1]); return [cx + x * s, cy + y * s]; };
  const considered = new Set(d.considered.map((g) => `${d.node[0] + DIRS[g][0]},${d.node[1] + DIRS[g][1]}`));
  ctx.font = '600 12px "Segoe UI", Tahoma, sans-serif';
  ctx.textAlign = 'center'; ctx.textBaseline = 'middle';
  for (const cell of d.cells) {
    const [x, y] = at(cell.at[0], cell.at[1]);
    hexPath(ctx, x, y, s * 0.56);
    ctx.fillStyle = cell.label === 'C' ? colors.cont : cell.label === 'E' ? colors.exp : cell.label === 'I' ? colors.hole : 'transparent';
    ctx.fill();
    ctx.lineWidth = considered.has(`${cell.at[0]},${cell.at[1]}`) ? 2.5 : 1;
    ctx.strokeStyle = considered.has(`${cell.at[0]},${cell.at[1]}`) ? colors.select : colors.node;
    ctx.stroke();
    ctx.fillStyle = cell.label === 'C' || cell.label === 'E' ? '#fff' : colors.text;
    ctx.fillText(cell.at[0] === d.node[0] && cell.at[1] === d.node[1] ? 'p' : cell.label, x, y);
  }
  const dec = d.decision;
  if (dec && dec.kind === 'expand') arrow(ctx, cx, cy, dec.dir, s);
  if (dec && dec.kind === 'contract' && d.expanded >= 0) arrow(ctx, cx, cy, d.expanded, s);

  const facts = [
    ['Particle', `#${d.particle} at (${d.node[0]}, ${d.node[1]})`],
    ['State', d.expanded >= 0 ? `expanded along direction ${d.expanded}` : 'contracted'],
    ['Own frame', `rotated ${d.orient.rot * 60}°${d.orient.mirror ? ', mirrored' : ''}`],
    ['Counted neighbours', d.considered.length ? d.considered.map((g) => `d${g}`).join(', ') : 'none'],
    ['Connected', d.connected ? 'yes' : 'no'],
    ['Sees leader team (Π)', d.in_pi ? 'yes' : 'no'],
    ['Would do now', dec ? `${dec.kind}${dec.kind === 'expand' ? ` toward d${dec.dir}` : ''} (${dec.rule})` : 'nothing'],
    ['Why', d.reason],
    ['Committed action', d.pending ? `${d.pending.kind}${d.pending.kind === 'expand' ? ` toward d${d.pending.dir}` : ''} (${d.pending.rule}), decided on an earlier look` : 'none'],
  ];
  ui.inspFacts.replaceChildren(...facts.flatMap(([k, v]) => {
    const dt = document.createElement('dt'); dt.textContent = k;
    const dd = document.createElement('dd'); dd.textContent = v;
    return [dt, dd];
  }));
  ui.inspCanvas.title = Object.entries(LABEL).map(([k, v]) => `${k} = ${v}`).join(', ');
}

// ------------------------------------------------------------ status

// One scheduler event in words (for stepping and replay).
function describeEvent(e) {
  if (!e) return 'none yet';
  const who = `#${e.i} · particle ${e.p}`;
  switch (e.kind) {
    case 'look':
      if (!e.decision) return `${who} looks: no rule applies, stays`;
      return `${who} looks: will ${e.decision === 'contract' ? 'contract' : `expand toward d${e.decision.expand}`} (${e.rule})`;
    case 'expand': return `${who} expands toward d${e.dir} (${e.rule})`;
    case 'expand-blocked': return `${who} cannot expand toward d${e.dir}: that edge is already taken`;
    case 'contract': return `${who} contracts from (${e.from}) into (${e.to})`;
    case 'contract-blocked': return `${who} cannot contract into (${e.to}): node occupied, stays expanded`;
    default: return `${who} ${e.kind}`;
  }
}

function describeRound(r) {
  if (!r) return 'none finished yet';
  return `#${r.round}${r.complete ? '' : ' (cut short)'}: ${r.expansions} expanded, ${r.contractions} contracted`
    + `${r.blocked_expansions + r.blocked_contractions ? `, ${r.blocked_expansions + r.blocked_contractions} blocked` : ''}`;
}

function updateStatus() {
  const st = JSON.parse(engine.status_json());
  const items = [
    ['Events', engine.events()],
    ['Rounds', engine.rounds()],
    ['Particles', `${st.particles}: ${st.particles - st.expanded} contracted, ${st.expanded} expanded`],
    ['Hole nodes', st.in_nodes],
    ['Last round', describeRound(JSON.parse(engine.last_round_json()))],
    ['Last event', describeEvent(JSON.parse(engine.last_event_json()))],
    ['Connectivity breaks', st.connectivity_violations],
  ];
  ui.status.replaceChildren(...items.flatMap(([k, v]) => {
    const dt = document.createElement('dt'); dt.textContent = k;
    const dd = document.createElement('dd'); dd.textContent = v;
    return [dt, dd];
  }));
  furthest = Math.max(furthest, engine.events());
  ui.replay.max = furthest;
  ui.replay.value = engine.events();
  if (engine.is_finished()) {
    const ok = st.success;
    ui.verdict.className = `verdict ${ok ? 'ok' : 'bad'}`;
    ui.verdict.textContent = ok
      ? st.leaders.length === 1 ? 'Done: holes compacted, one leader elected.' : `Done: holes compacted, ${st.leaders.length} mutually adjacent leaders elected.`
      : st.finish === 'limit'
        ? `Stopped at the round limit without settling (${st.verdict}).`
        : `Settled, but not as Theorem 5.1 predicts: ${describe(st)}.`;
  } else {
    ui.verdict.className = 'verdict';
    ui.verdict.textContent = '';
  }
}

function describe(st) {
  const parts = [];
  if (st.in_nodes) parts.push(`${st.in_nodes} hole node${st.in_nodes > 1 ? 's' : ''} left`);
  if (!st.leaders_in_pi) parts.push(st.leaders.length > 3 ? `${st.leaders.length} contracted particles remain` : 'leaders are not mutually adjacent');
  if (st.connectivity_violations) parts.push('connectivity broke');
  return parts.join(', ');
}

// ------------------------------------------------------------ loading

function specText() {
  const v = ui.spec.value;
  if (v === '__random') return `random:${ui.rndN.value},${ui.rndH.value},${ui.rndS.value}`;
  if (v === '__custom') return ui.custom.value;
  return v;
}

function load(text = specText(), keepView = false) {
  let next;
  try {
    next = new PlanarEngine(text, ui.algo.value, ui.sched.value, Number(ui.seed.value) || 0,
      ui.walls.value, ui.contract.value, Number(ui.delay.value) || 0);
  } catch (e) {
    ui.msg.textContent = String(e);
    return false;
  }
  if (engine) engine.free();
  engine = next;
  ui.msg.textContent = '';
  selected = -1;
  furthest = 0;
  ui.inspBody.hidden = true;
  setMode('idle');
  if (!keepView) fitView();
  render();
  updateStatus();
  return true;
}

function setMode(m) {
  mode = m;
  ui.play.textContent = m === 'play' ? 'Pause' : 'Play';
}

// ------------------------------------------------------------ loop

function frame() {
  if (engine && mode !== 'idle') {
    const n = mode === 'fast' ? 20000 : Number(ui.speed.value);
    engine.step_many(n);
    if (engine.is_finished()) setMode('idle');
    render();
    updateStatus();
  }
  requestAnimationFrame(frame);
}

// ------------------------------------------------------------ input

ui.spec.addEventListener('change', () => {
  ui.randomOpts.hidden = ui.spec.value !== '__random';
  ui.custom.hidden = ui.spec.value !== '__custom';
  if (ui.spec.value !== '__custom') load();
});
for (const el of [ui.algo, ui.sched, ui.walls, ui.contract]) el.addEventListener('change', () => load(specText(), true));
ui.apply.addEventListener('click', () => load());
ui.step.addEventListener('click', () => { setMode('idle'); engine.step(); render(); updateStatus(); });
ui.play.addEventListener('click', () => setMode(mode === 'play' ? 'idle' : 'play'));
ui.end.addEventListener('click', () => setMode('fast'));
ui.replay.addEventListener('input', () => { setMode('idle'); engine.seek(Number(ui.replay.value)); render(); updateStatus(); });

ui.edit.addEventListener('click', () => {
  editing = !editing;
  ui.edit.setAttribute('aria-pressed', String(editing));
  document.body.classList.toggle('editing', editing);
  if (editing) {
    setMode('idle');
    engine.seek(0);
    render(); updateStatus();
    ui.msg.textContent = 'Click lattice nodes to add or remove particles. The shape must stay connected.';
  } else {
    ui.msg.textContent = '';
  }
});

ui.copy.addEventListener('click', async () => {
  const art = engine.initial_art();
  ui.spec.value = '__custom'; ui.custom.hidden = false; ui.randomOpts.hidden = true;
  ui.custom.value = art;
  try { await navigator.clipboard.writeText(art); ui.msg.textContent = 'Shape copied as text.'; }
  catch { ui.msg.textContent = 'Shape placed in the text box below.'; }
});

ui.canvas.addEventListener('click', (ev) => {
  const rect = ui.canvas.getBoundingClientRect();
  const [q, r] = fromScreen(ev.clientX - rect.left, ev.clientY - rect.top);
  if (editing) {
    const nodes = pairs(engine.initial_nodes());
    const i = nodes.findIndex(([a, b]) => a === q && b === r);
    if (i >= 0) nodes.splice(i, 1); else nodes.push([q, r]);
    const text = nodes.map(([a, b]) => `${a},${b}`).join(' ');
    if (load(text, true)) {
      ui.spec.value = '__custom'; ui.custom.hidden = false; ui.randomOpts.hidden = true;
      ui.custom.value = engine.initial_art();
      ui.msg.textContent = 'Editing: click nodes to add or remove particles.';
    }
    return;
  }
  selected = engine.particle_at(q, r);
  if (selected < 0) ui.inspBody.hidden = true;
  render();
});

ui.theme.addEventListener('click', () => {
  const dark = document.body.classList.toggle('dark-mode');
  ui.theme.textContent = dark ? '☀️ Light' : '🌙 Dark';
  readColors(); render();
});

window.addEventListener('resize', () => { sizeCanvas(); if (engine) { fitView(); render(); } });

// ------------------------------------------------------------ start

async function start() {
  await init();
  for (const p of JSON.parse(planar_presets())) {
    const o = document.createElement('option');
    o.value = p.name; o.textContent = p.name; o.title = p.description;
    ui.spec.append(o);
  }
  for (const [v, t] of [['__random', 'Random shape…'], ['__custom', 'Custom (text)…']]) {
    const o = document.createElement('option'); o.value = v; o.textContent = t; ui.spec.append(o);
  }
  ui.spec.value = 'hex3-hole7';
  readColors();
  sizeCanvas();
  load();
  requestAnimationFrame(frame);
}

start().catch((err) => {
  console.error(err);
  ui.msg.textContent = 'Could not load the WebAssembly core. Serve the web folder over HTTP '
    + '(for example `python3 -m http.server`) instead of opening the file directly. ' + err;
});
