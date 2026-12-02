// Draws the solid block as one InstancedMesh. Which nodes exist and their
// colours are computed in Rust; instance i == Rust structure node i.
export function buildStructureMesh(scene, engine, sphereGeo) {
  const count = engine.structure_count();
  const positions = engine.structure_positions(); // Float32Array, 3 per node
  const colors = engine.structure_colors();       // Uint32Array, 0xRRGGBB

  const material = new THREE.MeshStandardMaterial({ color: 0xffffff, roughness: 0.9, metalness: 0.1 });
  const mesh = new THREE.InstancedMesh(sphereGeo, material, count);
  const dummy = new THREE.Object3D();
  const color = new THREE.Color();

  for (let i = 0; i < count; i++) {
    dummy.position.set(positions[i * 3], positions[i * 3 + 1], positions[i * 3 + 2]);
    dummy.updateMatrix();
    mesh.setMatrixAt(i, dummy.matrix);
    mesh.setColorAt(i, color.setHex(colors[i]));
  }

  scene.add(mesh);
  return mesh;
}
