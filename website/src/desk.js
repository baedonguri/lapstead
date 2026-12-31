/** The things on the desks. */
import * as T from "three";
import { mesh, paint, slab } from "./kit.js";
import { LAPTOP } from "./places.js";

const black = new T.MeshPhysicalMaterial({ color: "#0b0c0e", roughness: 0.22, clearcoat: 1, clearcoatRoughness: 0.1 });

/** The picture on a screen that is on: soft hills in the hue of the place. */
function wallpaper(hue) {
  const c = document.createElement("canvas");
  c.width = 512;
  c.height = 320;
  const g = c.getContext("2d"),
    sky = g.createLinearGradient(0, 0, 0, 320);
  sky.addColorStop(0, hue.pale);
  sky.addColorStop(1, hue.body);
  g.fillStyle = sky;
  g.fillRect(0, 0, 512, 320);
  for (const [y, a, color] of [
    [190, 40, hue.body],
    [250, -34, hue.deep],
  ]) {
    g.fillStyle = color;
    g.beginPath();
    g.moveTo(0, y);
    g.bezierCurveTo(150, y - a * 1.6, 300, y + a * 1.4, 512, y - a);
    g.lineTo(512, 320);
    g.lineTo(0, 320);
    g.fill();
  }
  const t = new T.CanvasTexture(c);
  t.colorSpace = T.SRGBColorSpace;
  return t;
}
/** Words on a dark screen. */
export function notice(text, ready) {
  const c = document.createElement("canvas"),
    g = c.getContext("2d");
  c.width = 1024;
  c.height = 256;
  const t = new T.CanvasTexture(c);
  t.colorSpace = T.SRGBColorSpace;
  const write = () => {
    g.clearRect(0, 0, 1024, 256);
    g.fillStyle = "#c9ccd2";
    g.font = '600 100px "Wanted Sans Variable", system-ui, sans-serif';
    g.textAlign = "center";
    g.textBaseline = "middle";
    g.fillText(text, 512, 132);
    t.needsUpdate = true;
  };
  write();
  void document.fonts.load('600 100px "Wanted Sans Variable"', text).then(() => {
    write();
    ready();
  });
  return new T.Mesh(
    new T.PlaneGeometry(5, 1.25),
    new T.MeshBasicMaterial({ map: t, transparent: true, depthWrite: false, toneMapped: false }),
  );
}
function screen(w, h, hue, r) {
  const group = new T.Group();
  const off = mesh(slab(w, h, 0.03, r, 0.004), black);
  const shape = slab(w, h, 0.012, r, 0.002),
    p = shape.attributes.position,
    uv = shape.attributes.uv;
  for (let i = 0; i < p.count; i++) uv.setXY(i, p.getX(i) / w + 0.5, p.getY(i) / h + 0.5);
  const on = mesh(
    shape,
    new T.MeshBasicMaterial({ map: wallpaper(hue), transparent: true, toneMapped: false }),
    0,
    0,
    0.016,
  );
  on.castShadow = false;
  off.castShadow = false;
  group.add(off, on);
  group.on = on;
  return group;
}
export function monitor([w, h], hue) {
  const g = new T.Group(),
    body = paint(hue.body),
    pad = 0.13;
  g.add(mesh(slab(w + pad * 2, h + pad * 2, 0.26, 0.2, 0.06), body));
  const s = screen(w, h, hue, 0.08);
  s.position.z = 0.135;
  g.add(s);
  g.screen = s;
  /** Without a foot it hangs on the stand of the one below. */
  g.stand = (height, hasFoot) => {
    const neck = mesh(slab(1.15, height + 0.9, 0.16, 0.05, 0.04), paint(hue.pale), 0, -h / 2 - height / 2 + 0.35, -0.5);
    neck.rotation.x = 0.1;
    g.add(neck);
    if (!hasFoot) return;
    const foot = mesh(slab(2.2, 1.8, 0.12, 0.16, 0.04), paint(hue.pale), 0, -h / 2 - height + 0.02, -0.1);
    foot.rotation.x = -Math.PI / 2;
    g.add(foot);
  };
  return g;
}
export function laptop(hue) {
  const g = new T.Group(),
    { w, h } = LAPTOP,
    body = paint(hue.pale, { roughness: 0.38 }),
    deep = 2.15;
  const base = mesh(slab(w + 0.16, deep, 0.13, 0.16, 0.04), body, 0, 0.085, 0);
  base.rotation.x = -Math.PI / 2;
  const well = mesh(slab(w - 0.3, 1.02, 0.02, 0.05, 0.004), paint(hue.deep, { roughness: 0.7 }), 0, 0.146, -0.34);
  well.rotation.x = -Math.PI / 2;
  const pad = mesh(slab(1.1, 0.68, 0.012, 0.06, 0.003), paint(hue.body), 0, 0.15, 0.66);
  pad.rotation.x = -Math.PI / 2;
  g.add(base, well, pad, keys(w - 0.38, 0.92, 13, 5, paint(hue.pale), 0.165, -0.34));
  const lid = new T.Group();
  lid.position.set(0, 0.13, -deep / 2 + 0.03);
  lid.rotation.x = -0.2;
  const s = screen(w, h, hue, 0.07);
  s.position.set(0, h / 2 + 0.1, 0.045);
  lid.add(mesh(slab(w + 0.16, h + 0.18, 0.075, 0.14, 0.025), body, 0, h / 2 + 0.09, 0), s);
  g.add(lid);
  g.screen = s;
  return g;
}
function keys(w, d, nx, nz, material, y, z) {
  const kx = w / nx,
    kz = d / nz,
    m = new T.InstancedMesh(slab(kx * 0.82, kz * 0.8, 0.035, 0.03, 0.01, 3).rotateX(-Math.PI / 2), material, nx * nz),
    at = new T.Matrix4();
  for (let i = 0; i < nx * nz; i++)
    m.setMatrixAt(i, at.setPosition(((i % nx) + 0.5) * kx - w / 2, y, z + (Math.floor(i / nx) + 0.5) * kz - d / 2));
  m.receiveShadow = true;
  return m;
}
export function keyboard(hue) {
  const g = new T.Group(),
    base = mesh(slab(3.1, 1.15, 0.12, 0.14, 0.04), paint(hue.pale), 0, 0.07, 0);
  base.rotation.x = -Math.PI / 2;
  g.add(base, keys(2.9, 0.98, 14, 5, paint("#ffffff"), 0.145, 0));
  return g;
}
export function mouse(hue) {
  const m = mesh(new T.SphereGeometry(0.5, 32, 20, 0, Math.PI * 2, 0, Math.PI / 2), paint(hue.pale));
  m.scale.set(0.58, 0.3, 0.92);
  return new T.Group().add(m);
}
export function mug(hue) {
  const g = new T.Group(),
    p = [
      [0, 0],
      [0.36, 0],
      [0.4, 0.05],
      [0.42, 0.85],
      [0.37, 0.85],
      [0.35, 0.1],
      [0, 0.1],
    ].map(([x, y]) => new T.Vector2(x, y));
  const m = paint(hue.mug ?? "#ffffff", { side: T.DoubleSide });
  const handle = mesh(new T.TorusGeometry(0.23, 0.055, 12, 30, Math.PI * 1.1), m, 0.4, 0.46, 0);
  handle.rotation.z = -Math.PI * 0.55;
  const coffee = mesh(
    new T.CircleGeometry(0.37, 32),
    new T.MeshStandardMaterial({ color: "#3a1c0c", roughness: 0.25 }),
    0,
    0.72,
    0,
  );
  coffee.rotation.x = -Math.PI / 2;
  g.add(mesh(new T.LatheGeometry(p, 44), m), handle, coffee);
  return g;
}
/** What everything stands on. Matt, so it keeps its hue. */
export const plinth = (hue, w, d, r = 0.45) => {
  const h = 1.3;
  const m = mesh(
    slab(w, d, h, r, 0.09, r > 1 ? 72 : 10),
    paint(hue.body, { roughness: 0.95, clearcoat: 0, specularIntensity: 0.25, envMapIntensity: 0.8 }),
    0,
    -h / 2,
    0,
  );
  m.rotation.x = -Math.PI / 2;
  return m;
};
