// Keeps one three.js mesh per Rust agent in sync with the simulation.
// Rust decides where every particle is and how it is stretched; this file
// only copies those numbers onto meshes.
const FLOATS = 10; // px,py,pz, qx,qy,qz,qw, sx,sy,sz

export class AgentRenderer {
  constructor(scene, engine, sphereGeo) {
    this.scene = scene;
    this.engine = engine;
    this.sphereGeo = sphereGeo;
    this.meshes = new Map(); // id -> { group, mesh, material }
  }

  sync() {
    const engine = this.engine;

    for (const id of engine.drain_spawned()) this.#spawn(id);

    const ids = engine.active_ids();
    const t = engine.active_transforms();
    for (let i = 0; i < ids.length; i++) {
      const entry = this.meshes.get(ids[i]);
      if (entry) applyTransform(entry, t, i * FLOATS);
    }

    for (const id of engine.drain_solidified()) {
      const entry = this.meshes.get(id);
      if (!entry) continue;
      entry.material.color.setHex(engine.wall_color());
      entry.material.roughness = 0.9;
      entry.material.metalness = 0.1;
      applyTransform(entry, engine.agent_transform(id), 0);
    }
  }

  #spawn(id) {
    const material = new THREE.MeshStandardMaterial({
      color: this.engine.agent_color(id), roughness: 0.2, metalness: 0.3,
    });
    const mesh = new THREE.Mesh(this.sphereGeo, material);
    const group = new THREE.Group();
    group.add(mesh);
    const entry = { group, mesh, material };
    applyTransform(entry, this.engine.agent_transform(id), 0);
    this.scene.add(group);
    this.meshes.set(id, entry);
  }
}

function applyTransform({ group, mesh }, t, o) {
  group.position.set(t[o], t[o + 1], t[o + 2]);
  group.quaternion.set(t[o + 3], t[o + 4], t[o + 5], t[o + 6]);
  mesh.scale.set(t[o + 7], t[o + 8], t[o + 9]);
}
