/** The desk behind the page. Scrolling turns to the next place, the plug connects the monitor, windows can be dragged. */
import * as T from "three";
import { RoomEnvironment } from "three/examples/jsm/environments/RoomEnvironment.js";
import { SVGLoader } from "three/examples/jsm/loaders/SVGLoader.js";
import { Pane, mesh, paint, slab } from "./kit.js";
import * as made from "./desk.js";
import { APPS, HUES, LAPTOP, ORDER, PLACES } from "./places.js";
import GLYPHS from "./glyphs.json";

const RADIUS = 10,
  TURN = (Math.PI * 2) / 3,
  PITCH = 0.21;
const clamp = (v, a = 0, b = 1) => Math.min(b, Math.max(a, v));
const smooth = (a, b, v) => {
  const k = clamp((v - a) / (b - a));
  return k * k * (3 - 2 * k);
};

export function createStage(canvas, { still, offText, onChange }) {
  const renderer = new T.WebGLRenderer({ canvas, antialias: true, alpha: true, powerPreference: "high-performance" });
  renderer.toneMapping = T.NeutralToneMapping;
  renderer.toneMappingExposure = 1.02;
  renderer.shadowMap.enabled = true;
  renderer.shadowMap.type = T.PCFShadowMap;
  const scene = new T.Scene(),
    camera = new T.PerspectiveCamera(26);
  const room = new T.PMREMGenerator(renderer);
  scene.environment = room.fromScene(new RoomEnvironment(), 0.04).texture;
  scene.environmentIntensity = 0.38;
  const sun = new T.DirectionalLight("#fff4e6", 3.1);
  sun.position.set(-8, 12, RADIUS + 7);
  sun.target.position.set(0, 1, RADIUS);
  sun.castShadow = true;
  sun.shadow.mapSize.set(2048, 2048);
  Object.assign(sun.shadow.camera, { left: -11, right: 11, top: 10, bottom: -8, near: 2, far: 40 });
  sun.shadow.radius = 5;
  sun.shadow.bias = -0.0008;
  sun.shadow.normalBias = 0.05;
  scene.add(sun, sun.target, new T.HemisphereLight("#ffffff", "#777777", 0.35));
  const floorPaint = new T.ShadowMaterial({ color: "#000000", opacity: 0.24 });
  const floor = mesh(new T.PlaneGeometry(90, 60), floorPaint, 0, -1.3, RADIUS);
  floor.rotation.x = -Math.PI / 2;
  floor.castShadow = false;
  scene.add(floor);

  /** Points around everything in a place, to fit it to the pixel. The top it stands on is round, so all of its points. */
  const edge = (g) =>
    g.children.flatMap((thing) => {
      if (thing.isMesh) {
        const at = thing.geometry.attributes.position;
        thing.updateMatrix();
        return Array.from({ length: at.count }, (_, n) =>
          new T.Vector3().fromBufferAttribute(at, n).applyMatrix4(thing.matrix),
        );
      }
      const { min, max } = new T.Box3().setFromObject(thing);
      return [min.x, max.x].flatMap((x) =>
        [min.y, max.y].flatMap((y) => [min.z, max.z].map((z) => new T.Vector3(x, y, z))),
      );
    });

  /* Places stand on a wheel. The one in front is full size, the others wait folded away. */
  const wheel = new T.Group();
  scene.add(wheel);
  const places = {};
  const put = (group, thing, x, y, z, turn = 0, k = 1) => {
    thing.position.set(x, y, z);
    thing.rotation.y = turn;
    thing.scale.setScalar(k);
    group.add(thing);
    return thing;
  };
  ORDER.forEach((name, i) => {
    const hue = HUES[name],
      seat = new T.Group(),
      g = new T.Group();
    const screens = {};
    for (const [id, d] of Object.entries(PLACES[name].displays)) {
      const body = id === "l" ? made.laptop(hue) : made.monitor(d.size, hue);
      put(g, body, ...d.at, d.turn, d.scale ?? 1);
      if (id !== "l") body.stand(d.at[1] - d.size[1] / 2);
      const [w, h] = id === "l" ? [LAPTOP.w, LAPTOP.h] : d.size;
      screens[id] = { body, node: body.screen, w, h, k: d.scale ?? 1 };
    }
    if (name === "home") {
      g.add(made.plinth(14.6, 6.6, 1.3, hue.body));
      put(g, made.keyboard(hue), 2.2, 0, 1.75, -0.04);
      put(g, made.mouse(hue), 4.6, 0, 1.8, -0.1);
      put(g, made.mug("#ffffff"), 6.1, 0, 1.5, 0.4);
    } else if (name === "office") {
      g.add(made.plinth(17.6, 6.4, 1.3, hue.body));
      put(g, made.keyboard(hue), -0.7, 0, 1.75);
      put(g, made.mouse(hue), 1.7, 0, 1.8, -0.1);
      put(g, made.mug("#ffd23c"), -3.4, 0, 1.75, 0.4);
    } else {
      g.add(made.plinth(8.6, 8.6, 1.3, hue.body, 4.3));
      put(g, made.mug("#ffffff"), 3.0, 0, 1.0, 0.5, 0.85);
    }
    places[name] = { g, seat, screens, edge: edge(g) };
    seat.rotation.y = i * TURN;
    g.position.z = RADIUS;
    seat.add(g);
    wheel.add(seat);
  });

  /* The cable from the monitor at home, and its plug. */
  const home = places.home,
    cablePaint = paint("#ffffff", { roughness: 0.4 });
  const cable = mesh(new T.BufferGeometry(), cablePaint);
  const plug = new T.Group();
  plug.add(
    mesh(slab(0.3, 0.2, 0.7, 0.08, 0.03).rotateY(Math.PI / 2), cablePaint, -0.35),
    mesh(
      slab(0.16, 0.08, 0.24, 0.03, 0.01).rotateY(Math.PI / 2),
      paint("#c9ccd2", { metalness: 0.9, roughness: 0.25 }),
      0.1,
    ),
  );
  const grip = new T.Mesh(new T.SphereGeometry(0.95, 12, 8), new T.MeshBasicMaterial({ visible: false }));
  grip.position.x = -0.3;
  const ring = new T.Mesh(
    new T.RingGeometry(0.72, 0.8, 48),
    new T.MeshBasicMaterial({ color: "#ffffff", transparent: true, side: T.DoubleSide }),
  );
  ring.rotation.x = -Math.PI / 2;
  ring.position.set(-0.3, -0.08, 0);
  plug.add(grip, ring);
  home.g.add(cable, plug);
  const lap = home.screens.l.body,
    side = (x) => new T.Vector3(x, 0.1, -0.35).applyAxisAngle(new T.Vector3(0, 1, 0), lap.rotation.y).add(lap.position);
  const port = side(LAPTOP.w / 2 + 0.2),
    rest = new T.Vector3(-0.9, 0.12, 2.35),
    tip = rest.clone();
  const drawCable = () => {
    const near = clamp(1 - tip.distanceTo(port) / 3),
      turn = Math.PI + T.MathUtils.lerp(-0.2, lap.rotation.y, near);
    plug.position.copy(tip);
    plug.rotation.y = turn;
    const back = new T.Vector3(-0.68, 0, 0).applyAxisAngle(new T.Vector3(0, 1, 0), turn).add(tip),
      out = new T.Vector3(-0.8, 0, 0.1).applyAxisAngle(new T.Vector3(0, 1, 0), turn).add(back);
    const curve = new T.CatmullRomCurve3(
      [
        new T.Vector3(1.6, 0.14, -1.3),
        new T.Vector3(0.1, 0.08, -0.9),
        ...(near > 0.5 ? [] : [new T.Vector3(-0.75, 0.08, 0.1), new T.Vector3(0.15, 0.08, 1.4)]),
        out,
        back,
      ],
      false,
      "centripetal",
    );
    cable.geometry.dispose();
    cable.geometry = new T.TubeGeometry(curve, 64, 0.065, 10);
  };

  /* Windows: white panes with the app on them. They belong to no place and fly along. */
  const loader = new SVGLoader(),
    glass = new T.MeshPhysicalMaterial({ color: "#ffffff", roughness: 0.55, clearcoat: 0.2, clearcoatRoughness: 0.4 });
  const label = (text) => {
    const c = document.createElement("canvas"),
      g = c.getContext("2d");
    c.width = 512;
    c.height = 128;
    const t = new T.CanvasTexture(c);
    t.colorSpace = T.SRGBColorSpace;
    t.anisotropy = 4;
    const write = () => {
      g.clearRect(0, 0, 512, 128);
      g.fillStyle = "#17181a";
      g.font = '600 74px "Wanted Sans Variable", system-ui, sans-serif';
      g.textAlign = "center";
      g.textBaseline = "middle";
      g.fillText(text, 256, 66);
      t.needsUpdate = true;
    };
    write();
    void document.fonts.load('600 74px "Wanted Sans Variable"').then(() => {
      write();
      wake();
    });
    return new T.Mesh(
      new T.PlaneGeometry(1.6, 0.4),
      new T.MeshBasicMaterial({ map: t, transparent: true, depthWrite: false }),
    );
  };
  const lights = ["#ff5f57", "#febc2e", "#28c840"].map((c) => paint(c));
  const wins = APPS.map((app, i) => {
    const node = new T.Group(),
      pane = new Pane(glass),
      front = new T.Group();
    const tile = mesh(
      slab(1, 1, 0.12, 0.24, 0.035),
      paint(app.color, { roughness: 0.55, clearcoat: 0.15 }),
      0,
      0,
      0.05,
    );
    const shapes = loader
      .parse(`<svg xmlns="http://www.w3.org/2000/svg"><path d="${GLYPHS[app.id]}"/></svg>`)
      .paths.flatMap((p) => p.toShapes());
    const glyph = mesh(
      new T.ExtrudeGeometry(shapes, { depth: 1.1, bevelEnabled: false, curveSegments: 6 }),
      paint("#ffffff"),
      -0.31,
      0.31,
      0.1,
    );
    glyph.scale.set(0.62 / 24, -0.62 / 24, 0.05);
    glyph.material.side = T.DoubleSide;
    const name = label(app.name);
    name.position.set(0, -0.82, 0.004);
    front.add(tile, glyph, name);
    const dots = new T.Group();
    lights.forEach((m, n) => dots.add(mesh(new T.SphereGeometry(0.045, 14, 10), m, n * 0.15, 0, 0)));
    node.add(pane.mesh, front, dots);
    pane.mesh.userData.win = i;
    scene.add(node);
    return {
      app,
      node,
      pane,
      front,
      dots,
      name,
      pos: new T.Vector3(),
      vel: new T.Vector3(),
      quat: new T.Quaternion(),
      w: 1,
      h: 1,
      vw: 0,
      vh: 0,
      slot: null,
      wait: 0,
      lift: 0,
      seed: i * 1.7,
    };
  });

  /* What is true now. */
  let slots = {
    home: { ...PLACES.home.pile },
    office: { ...PLACES.office.windows },
    laptop: { ...PLACES.laptop.windows },
  };
  let state = "off",
    at = 0,
    want = 0,
    place = "home",
    run = 0,
    lit = 0,
    held = null;
  let width = 1,
    height = 1,
    frames = null,
    awakeUntil = 0,
    frame = 0,
    last = 0,
    visible = true;
  const look = { x: 0, y: 0, tx: 0, ty: 0 };
  const wake = (ms = 1600) => {
    awakeUntil = Math.max(awakeUntil, performance.now() + ms);
    if (!frame && visible) {
      last = performance.now();
      frame = requestAnimationFrame(tick);
    }
  };
  const away = () =>
    place === "home" && state !== "home"
      ? 0
      : APPS.filter(({ id }) =>
          slots[place][id].some((v, i) =>
            i ? Math.abs(v - PLACES[place].windows[id][i]) > 0.03 : v !== PLACES[place].windows[id][0],
          ),
        ).length;
  const tell = () => onChange({ place, state, away: away() });
  const send = (name, where, gap = 70) => {
    slots[name] = { ...where };
    wins.forEach((w, i) => (w.wait = still ? 0 : i * gap));
    wake(3000);
  };

  async function connect() {
    if (state !== "off") return;
    const me = ++run;
    state = "mess";
    held = null;
    tell();
    wake(4000);
    if (!still) await new Promise((r) => setTimeout(r, 420));
    if (me !== run) return;
    send("home", PLACES.home.mess, 20);
    if (!still) await new Promise((r) => setTimeout(r, 1500));
    if (me !== run) return;
    state = "home";
    send("home", PLACES.home.windows);
    tell();
  }
  function disconnect() {
    run++;
    state = "off";
    send("home", PLACES.home.pile, 40);
    tell();
  }
  function restore() {
    send(place, PLACES[place].windows);
    tell();
  }

  const m4 = new T.Matrix4(),
    v3 = new T.Vector3(),
    q = new T.Quaternion(),
    s3 = new T.Vector3();
  function target(w, i) {
    const { screens, seat, g } = places[place],
      slot = slots[place][w.app.id],
      [d, x, y, sw, sh] = slot,
      s = screens[d];
    // Where the place will stand, so windows don't shrink with it while it unfolds.
    const angle = wheel.rotation.y + seat.rotation.y;
    m4.makeRotationY(angle)
      .multiply(new T.Matrix4().makeTranslation(0, g.position.y, RADIUS))
      .multiply(s.body.matrix);
    if (d === "l") m4.multiply(s.node.parent.matrix);
    m4.multiply(s.node.matrix);
    const loose = place === "home" && state !== "home",
      gap = 0.09 * (loose ? 0 : 1);
    v3.set((x + sw / 2 - 0.5) * s.w, (0.5 - y - sh / 2) * s.h, (loose ? 0.12 + i * 0.12 : 0.2) + w.lift).applyMatrix4(
      m4,
    );
    q.setFromRotationMatrix(m4.extractRotation(m4));
    if (loose)
      q.multiply(
        new T.Quaternion().setFromEuler(
          new T.Euler(Math.sin(w.seed) * 0.05, Math.cos(w.seed * 2) * 0.06, Math.sin(w.seed * 3) * 0.07),
        ),
      );
    const fly = Math.sin(clamp(((at % 1) + 1) % 1) * Math.PI);
    if (fly > 0.02) {
      v3.z += fly * 2.2;
      v3.y += fly * (1 + Math.sin(w.seed * 2) * 1.3);
      v3.x += fly * Math.cos(w.seed * 3) * 2.4;
      q.multiply(
        new T.Quaternion().setFromEuler(
          new T.Euler(fly * Math.sin(w.seed) * 0.5, fly * Math.cos(w.seed) * 0.7, fly * 0.25 * Math.sin(w.seed * 4)),
        ),
      );
    }
    return [(sw * s.w - gap) * s.k, (sh * s.h - gap) * s.k];
  }
  /** How far the camera is and where on the page it looks, so that a place exactly touches the edges of its box. */
  function fitted(name, { left, top, right, bottom, x: across = 0.5, y: down = 0.5 }) {
    const mid = name === "laptop" ? 1.35 : 2.05,
      zoom = height / 2 / Math.tan((camera.fov * Math.PI) / 360);
    const seen = (far) => {
      const [x0, y0, x1, y1] = places[name].edge.reduce(
        (b, p) => {
          const up = p.y - mid,
            k = zoom / (far - up * Math.sin(PITCH) - p.z * Math.cos(PITCH)),
            x = p.x * k,
            y = (p.z * Math.sin(PITCH) - up * Math.cos(PITCH)) * k;
          return [Math.min(b[0], x), Math.min(b[1], y), Math.max(b[2], x), Math.max(b[3], y)];
        },
        [Infinity, Infinity, -Infinity, -Infinity],
      );
      return { x0, y0, x1, y1 };
    };
    let near = 12,
      far = 400;
    for (let n = 0; n < 30; n++) {
      const half = (near + far) / 2,
        b = seen(half);
      if (b.x1 - b.x0 > right - left || b.y1 - b.y0 > bottom - top) near = half;
      else far = half;
    }
    const b = seen(far),
      x = T.MathUtils.lerp(left - b.x0, right - b.x1, across);
    return { frame: [far, x, T.MathUtils.lerp(top - b.y0, bottom - b.y1, down), mid], left: x + b.x0, right: x + b.x1 };
  }
  // The dark monitor says why it is dark.
  const notice = made.notice(offText, () => wake());
  notice.position.z = 0.04;
  home.screens.a.node.add(notice);
  let first = true;
  function tick(now) {
    frame = 0;
    const dt = Math.min(0.034, (now - last) / 1000 || 0.016);
    last = now;
    const ease = (r) => (still || first ? 1 : 1 - Math.exp(-dt * r));
    at += (want - at) * ease(9);
    if (Math.abs(want - at) < 0.0005) at = want;
    look.x += (look.tx - look.x) * ease(5);
    look.y += (look.ty - look.y) * ease(5);
    const nearest = ORDER[clamp(Math.round(at), 0, 2)];
    if (nearest !== place) {
      place = nearest;
      held = null;
      wins.forEach((w, i) => (w.wait = still ? 0 : i * 45));
      tell();
    }
    wheel.rotation.y = -at * TURN;
    ORDER.forEach((name, i) => {
      const p = places[name],
        k = smooth(0.52, 0.1, Math.abs(at - i));
      p.g.visible = k > 0.01;
      p.g.scale.setScalar(Math.max(k, 0.001));
    });
    // Cable and monitor.
    const goal = held?.plug ? held.to : state === "off" ? rest : port;
    if (tip.distanceToSquared(goal) > 1e-6 || first) {
      tip.lerp(goal, ease(held?.plug ? 40 : 9));
      drawCable();
    }
    lit += ((state === "off" ? 0 : 1) - lit) * ease(8);
    home.screens.a.node.on.material.opacity = lit;
    notice.material.opacity = 1 - lit;
    notice.visible = lit < 0.99;
    const pulse = (now / 1700) % 1;
    ring.visible = state === "off";
    ring.scale.setScalar(still ? 1 : 0.7 + pulse * 0.8);
    ring.material.opacity = still ? 0.8 : (1 - pulse) * 0.9;
    wheel.updateMatrixWorld(true);
    // Windows on springs.
    let moving = 0;
    if (first) scene.updateMatrixWorld(true);
    wins.forEach((w, i) => {
      const [tw, th] = target(w, i);
      if (w.wait > 0) {
        w.wait -= dt * 1000;
        moving = 1;
      } else if (still || first) {
        w.pos.copy(v3);
        w.quat.copy(q);
        w.w = tw;
        w.h = th;
      } else {
        const k = held?.win === i ? 420 : 95,
          c = held?.win === i ? 36 : 15.5;
        w.vel.addScaledVector(s3.copy(v3).sub(w.pos), k * dt).multiplyScalar(Math.exp(-c * dt));
        w.pos.addScaledVector(w.vel, dt);
        w.quat.slerp(q, 1 - Math.exp(-dt * 10));
        w.vw = (w.vw + (tw - w.w) * 95 * dt) * Math.exp(-15.5 * dt);
        w.vh = (w.vh + (th - w.h) * 95 * dt) * Math.exp(-15.5 * dt);
        w.w = Math.max(0.2, w.w + w.vw * dt);
        w.h = Math.max(0.2, w.h + w.vh * dt);
        moving = Math.max(moving, w.vel.lengthSq(), w.pos.distanceToSquared(v3));
      }
      const lift = held?.win === i ? 0.45 : 0;
      w.lift += (lift - w.lift) * ease(14);
      w.node.position.copy(w.pos);
      // On the way it stays in front of the screens instead of cutting through them.
      w.node.position.z += Math.min(1.4, w.pos.distanceTo(v3) * 0.9);
      w.node.quaternion.copy(w.quat);
      w.pane.size(w.w, w.h);
      const k = Math.min(w.w * 0.42, w.h * 0.36, 1.05),
        named = w.h > 0.8;
      w.front.scale.setScalar(k);
      w.front.position.set(0, named ? k * 0.28 : 0, 0.05);
      w.name.visible = named;
      w.dots.visible = w.h > 1.1;
      w.dots.position.set(-w.w / 2 + 0.17, w.h / 2 - 0.17, 0.045);
    });
    // Camera: from the frame of one place to that of the next.
    const i = clamp(Math.floor(at), 0, 1),
      [far, x, y, mid] = frames[i].map((v, n) => T.MathUtils.lerp(v, frames[i + 1][n], at - i));
    const yaw = look.x * 0.2 + (1 - Math.cos(at * Math.PI * 2)) * 0.05,
      pitch = PITCH + look.y * 0.09;
    camera.position.set(
      Math.sin(yaw) * Math.cos(pitch) * far,
      mid + Math.sin(pitch) * far,
      RADIUS + Math.cos(yaw) * Math.cos(pitch) * far,
    );
    camera.lookAt(0, mid, RADIUS);
    // On a tall phone the desk is far away.
    Object.assign(camera, { near: Math.max(1, far - 30), far: far + 60 });
    camera.setViewOffset(width, height, width / 2 - x, height / 2 - y, width, height);
    renderer.render(scene, camera);
    canvas.dataset.ready = "1";
    first = false;
    if (
      moving > 1e-6 ||
      held ||
      Math.abs(want - at) > 0 ||
      (state === "off" && place === "home" && !still) ||
      Math.abs(look.tx - look.x) + Math.abs(look.ty - look.y) > 0.002
    )
      awakeUntil = Math.max(awakeUntil, now + 200);
    if (now < awakeUntil && visible) frame = requestAnimationFrame(tick);
  }

  /* Pointer: hover, drag a window, pull the plug. */
  const ray = new T.Raycaster(),
    mouse = new T.Vector2(),
    plane = new T.Plane(),
    hit = new T.Vector3();
  const aim = (e) => {
    mouse.set((e.clientX / width) * 2 - 1, 1 - ((e.clientY - canvas.getBoundingClientRect().top) / height) * 2);
    ray.setFromCamera(mouse, camera);
  };
  const pick = () => {
    if (state === "off" && place === "home" && ray.intersectObject(grip).length) return { plug: true };
    const free = place !== "home" || state === "home",
      h = free && ray.intersectObjects(wins.map((w) => w.pane.mesh))[0];
    return h ? { win: h.object.userData.win, point: h.point } : null;
  };
  canvas.addEventListener("pointerdown", (e) => {
    if (e.button) return;
    aim(e);
    const got = pick();
    if (!got) return;
    e.preventDefault();
    canvas.setPointerCapture(e.pointerId);
    if (got.plug) {
      plane.setFromNormalAndCoplanarPoint(new T.Vector3(0, 1, 0), home.g.localToWorld(tip.clone()));
      ray.ray.intersectPlane(plane, hit);
      held = { plug: true, to: tip.clone(), off: home.g.worldToLocal(hit.clone()).sub(tip), far: 0 };
    } else {
      const slot = slots[place][APPS[got.win].id];
      held = { win: got.win, slot: [...slot], from: spot(slot[0]) };
    }
    canvas.style.cursor = "grabbing";
    wake();
  });
  /** The pointer on a display, in shares of it. */
  function spot(id) {
    const s = places[place].screens[id];
    s.node.getWorldPosition(v3);
    s.node.getWorldQuaternion(q);
    plane.setFromNormalAndCoplanarPoint(new T.Vector3(0, 0, 1).applyQuaternion(q), v3);
    if (!ray.ray.intersectPlane(plane, hit)) return null;
    const p = s.node.worldToLocal(hit.clone());
    return [p.x / s.w + 0.5, 0.5 - p.y / s.h];
  }
  addEventListener("pointermove", (e) => {
    if (e.pointerType === "mouse" && !still) {
      look.tx = (e.clientX / width) * 2 - 1;
      look.ty = (e.clientY / height) * 2 - 1;
      if (visible) wake(300);
    }
    if (!visible) return;
    aim(e);
    if (held?.plug) {
      if (!ray.ray.intersectPlane(plane, hit)) return;
      const to = home.g.worldToLocal(hit.clone()).sub(held.off);
      to.set(clamp(to.x, port.x - 0.1, 5), 0.12, clamp(to.z, -0.6, 3));
      held.far = Math.max(held.far, to.distanceTo(rest));
      held.to.copy(to);
      if (to.distanceTo(port) < 0.85) {
        held = null;
        canvas.style.cursor = "";
        void connect();
      }
    } else if (held) {
      // It moves to the display whose middle the pointer is closest to.
      const { screens } = places[place];
      const id = Object.keys(screens)
        .map((id) => [id, spot(id)])
        .filter(([, p]) => p)
        .sort((a, b) => Math.hypot(a[1][0] - 0.5, a[1][1] - 0.5) - Math.hypot(b[1][0] - 0.5, b[1][1] - 0.5))[0]?.[0];
      const p = id && spot(id);
      if (!p) return;
      const [d, x, y, w, h] = held.slot,
        s = screens[id],
        old = screens[d],
        nw = Math.min(0.9, (w * old.w) / s.w),
        nh = Math.min(0.9, (h * old.h) / s.h);
      const gx = (held.from[0] - x) / w,
        gy = (held.from[1] - y) / h;
      slots[place] = {
        ...slots[place],
        [APPS[held.win].id]: [
          id,
          clamp(p[0] - gx * nw, -0.25, 1.25 - nw),
          clamp(p[1] - gy * nh, -0.15, 1.1 - nh),
          nw,
          nh,
        ],
      };
      wake();
    } else if (e.target === canvas) canvas.style.cursor = pick() ? "grab" : "";
  });
  const drop = () => {
    if (!held) return;
    const h = held;
    held = null;
    canvas.style.cursor = "";
    if (h.plug && h.far < 0.15) void connect();
    else if (h.win !== undefined) tell();
    wake();
  };
  addEventListener("pointerup", drop);
  addEventListener("pointercancel", drop);

  tell();
  return {
    connect,
    disconnect,
    restore,
    /** Scroll position in places: 0 home, 1 office, 2 laptop. */
    go(p) {
      if (p !== want) {
        want = p;
        wake();
      }
    },
    /** The size of the window, and the box of each place with its position there as in CSS. Says where the places end. */
    fit(w, h, boxes) {
      width = w;
      height = h;
      const ends = ORDER.map((name) => fitted(name, boxes[name]));
      frames = ends.map((e) => e.frame);
      camera.aspect = w / h;
      camera.updateProjectionMatrix();
      renderer.setPixelRatio(Math.min(devicePixelRatio, w < 700 ? 2 : 1.75));
      renderer.setSize(w, h, false);
      wake();
      return ends;
    },
    show(on) {
      visible = on;
      if (on) wake();
      else {
        cancelAnimationFrame(frame);
        frame = 0;
      }
    },
  };
}
