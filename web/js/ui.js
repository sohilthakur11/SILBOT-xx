// DOM wiring: buttons, slider, theme, event log, shift-click funnel placement.
// Raycasting needs three.js so it stays here; deciding whether a clicked
// node can take a funnel is done in Rust.
export function setupUI({ engine, scene, camera, structureMesh }) {
  const btnAutoFill = document.getElementById('btn-autofill');
  const btnPutFunnel = document.getElementById('btn-put-funnel');
  const btnRemoveFunnel = document.getElementById('btn-remove-funnel');
  const btnTheme = document.getElementById('btn-theme');
  const speedSlider = document.getElementById('speed-slider');
  const speedLabel = document.getElementById('speed-label');
  const eventLog = document.getElementById('event-log');
  const btnBig = document.getElementById('btn-size-big');
  const btnSmall = document.getElementById('btn-size-small');
  const stepEl = document.getElementById('sim-step');
  const countEl = document.getElementById('agent-count');
  const roundEl = document.getElementById('round-number');
  const expandedEl = document.getElementById('round-expanded');
  const contractedEl = document.getElementById('round-contracted');
  const nowExpandedEl = document.getElementById('now-expanded');
  const nowContractedEl = document.getElementById('now-contracted');
  // Phases of an expanded particle, in engine.state_counts() order 1..4.
  const phaseEls = [
    document.getElementById('state-expanding'),
    document.getElementById('state-waiting'),
    document.getElementById('state-finishing-expansion'),
    document.getElementById('state-contracting'),
  ];
  const MAX_LOG_ENTRIES = 300;

  const raycaster = new THREE.Raycaster();
  const mouse = new THREE.Vector2();
  const funnelGeo = new THREE.ConeGeometry(0.8, 1.5, 16);
  funnelGeo.rotateX(Math.PI);
  const funnelMat = new THREE.MeshStandardMaterial({ color: 0x333333, metalness: 0.8 });
  const funnelMeshes = [];
  let isAutoFilling = false;
  let isDarkMode = false;

  // ---- cavity size (page reload with ?size=...) ----
  const currentSize = engine.size_name();
  const active = currentSize === 'small' ? btnSmall : btnBig;
  const inactive = currentSize === 'small' ? btnBig : btnSmall;
  active.style.backgroundColor = 'var(--text-heading)';
  inactive.style.backgroundColor = 'var(--text-muted)';
  btnBig.addEventListener('click', () => { if (currentSize !== 'big') window.location.search = '?size=big'; });
  btnSmall.addEventListener('click', () => { if (currentSize !== 'small') window.location.search = '?size=small'; });

  function logMessage(message) {
    const time = new Date().toLocaleTimeString('en-US', { hour12: false });
    const div = document.createElement('div');
    div.className = 'log-entry';
    const stamp = document.createElement('span');
    stamp.className = 'log-time';
    stamp.textContent = `[${time}]`;
    div.append(stamp, ` ${message}`);
    eventLog.appendChild(div);
    // One line is logged per round, so drop the oldest lines on long runs.
    while (eventLog.childElementCount > MAX_LOG_ENTRIES) eventLog.firstElementChild.remove();
    eventLog.scrollTop = eventLog.scrollHeight;
  }

  function drainEngineLogs() {
    const text = engine.drain_logs();
    if (text) text.split('\n').forEach(logMessage);
  }
  drainEngineLogs(); // "System initialized in ... mode"

  // ---- theme ----
  btnTheme.addEventListener('click', () => {
    isDarkMode = !isDarkMode;
    document.body.classList.toggle('dark-mode', isDarkMode);
    btnTheme.innerText = isDarkMode ? '☀️ Light' : '🌙 Dark';
    const bg = engine.background_color(isDarkMode);
    scene.background.setHex(bg);
    scene.fog.color.setHex(bg);
  });

  // ---- speed ----
  speedSlider.addEventListener('input', (e) => {
    const v = parseFloat(e.target.value);
    engine.set_speed(v);
    speedLabel.innerText = `Speed: ${v}x`;
  });
  speedSlider.addEventListener('change', (e) => {
    logMessage(`Simulation speed set to ${parseFloat(e.target.value)}x`);
  });

  // ---- funnel placement ----
  window.addEventListener('pointerdown', (event) => {
    if (isAutoFilling || event.target.closest('#ui-overlay')) return;
    const isMobile = window.innerWidth <= 768;
    if (!isMobile && !event.shiftKey) return;

    mouse.x = (event.clientX / window.innerWidth) * 2 - 1;
    mouse.y = -(event.clientY / window.innerHeight) * 2 + 1;
    raycaster.setFromCamera(mouse, camera);

    const hit = raycaster.intersectObject(structureMesh)[0];
    if (!hit || hit.instanceId === undefined) return;

    const p = engine.place_funnel_at_structure_node(hit.instanceId);
    if (p.length !== 3) return; // not a top node, or column already has a funnel

    const funnel = new THREE.Mesh(funnelGeo, funnelMat);
    funnel.position.set(p[0], p[1], p[2]);
    scene.add(funnel);
    funnelMeshes.push(funnel);
    btnAutoFill.disabled = false;
    btnAutoFill.style.backgroundColor = '#10b981';
  });

  btnPutFunnel.addEventListener('click', () => {
    if (isAutoFilling) return;
    logMessage(window.innerWidth <= 768
      ? 'ACTION: Tap the purple nodes at the top of the cavity to place a funnel.'
      : 'ACTION: Hold SHIFT and click on the purple nodes at the top to place a funnel.');
  });

  btnRemoveFunnel.addEventListener('click', () => {
    engine.remove_funnels();
    funnelMeshes.forEach((m) => scene.remove(m));
    funnelMeshes.length = 0;
    if (isAutoFilling) {
      isAutoFilling = false;
      engine.set_auto_fill(false);
      logMessage('Auto-fill stopped.');
      btnAutoFill.innerText = 'Start Auto-Fill';
    }
    btnAutoFill.disabled = true;
    btnAutoFill.style.backgroundColor = '';
  });

  btnAutoFill.addEventListener('click', () => {
    isAutoFilling = !isAutoFilling;
    engine.set_auto_fill(isAutoFilling);
    if (isAutoFilling) {
      logMessage('Auto-fill started. Injecting particles...');
      btnAutoFill.innerText = 'Stop Auto-Fill';
      btnAutoFill.style.backgroundColor = '#ef4444';
    } else {
      logMessage('Auto-fill stopped.');
      btnAutoFill.innerText = 'Start Auto-Fill';
      btnAutoFill.style.backgroundColor = '#10b981';
    }
  });

  function refresh() {
    drainEngineLogs();
    stepEl.innerText = engine.solidified_count();
    countEl.innerText = engine.agent_count();
    roundEl.innerText = engine.round_number();
    // Last completed round: [number, expanded, contracted, ...].
    const last = engine.last_round();
    expandedEl.innerText = last[1];
    contractedEl.innerText = last[2];
    // Live states: [contracted, expanding, waiting, finishing, contracting, solidified].
    const counts = engine.state_counts();
    nowContractedEl.innerText = counts[0];
    nowExpandedEl.innerText = counts[1] + counts[2] + counts[3] + counts[4];
    phaseEls.forEach((el, i) => { el.innerText = counts[i + 1]; });
  }

  return { refresh, logMessage };
}
