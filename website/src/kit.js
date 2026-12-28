/** The 3D design system: one way to make a body, a slab with a soft edge, and one paint. */
import * as T from "three";

export function rounded(w, h, r) {
  const s = new T.Shape(),
    x = -w / 2,
    y = -h / 2;
  r = Math.min(r, w / 2, h / 2);
  s.moveTo(x + r, y);
  s.lineTo(x + w - r, y).absarc(x + w - r, y + r, r, -Math.PI / 2, 0);
  s.lineTo(x + w, y + h - r).absarc(x + w - r, y + h - r, r, 0, Math.PI / 2);
  s.lineTo(x + r, y + h).absarc(x + r, y + h - r, r, Math.PI / 2, Math.PI);
  s.lineTo(x, y + r).absarc(x + r, y + r, r, Math.PI, Math.PI * 1.5);
  return s;
}
/** A slab facing z, centred. */
export function slab(w, h, d, r = 0.12, edge = 0.03, detail = 8) {
  edge = Math.min(edge, d / 2 - 0.001);
  const g = new T.ExtrudeGeometry(rounded(w - edge * 2, h - edge * 2, Math.max(r - edge, 0.001)), {
    depth: d - edge * 2,
    bevelSize: edge,
    bevelThickness: edge,
    bevelSegments: 4,
    curveSegments: detail,
  });
  return g.translate(0, 0, -(d - edge * 2) / 2);
}
export const paint = (color, more) =>
  new T.MeshPhysicalMaterial({
    color,
    roughness: 0.58,
    clearcoat: 0.18,
    clearcoatRoughness: 0.45,
    specularIntensity: 0.55,
    ...more,
  });
export function mesh(geometry, material, x = 0, y = 0, z = 0) {
  const m = new T.Mesh(geometry, material);
  m.position.set(x, y, z);
  m.castShadow = m.receiveShadow = true;
  return m;
}
/** A slab that changes size without stretching its corners. */
export class Pane {
  constructor(material, d = 0.09) {
    this.geometry = slab(1, 1, d, 0.13, 0.025, 6);
    const p = this.geometry.attributes.position;
    this.base = p.array.slice();
    this.mesh = mesh(this.geometry, material);
    this.mesh.frustumCulled = false;
    this.w = this.h = 0;
  }
  size(w, h) {
    if (Math.abs(w - this.w) + Math.abs(h - this.h) < 1e-4) return;
    this.w = w;
    this.h = h;
    const p = this.geometry.attributes.position,
      b = this.base;
    for (let i = 0; i < b.length; i += 3) {
      p.array[i] = b[i] + (Math.sign(b[i]) * (w - 1)) / 2;
      p.array[i + 1] = b[i + 1] + (Math.sign(b[i + 1]) * (h - 1)) / 2;
    }
    p.needsUpdate = true;
    this.geometry.computeBoundingSphere(); // or the pointer misses it
  }
}
