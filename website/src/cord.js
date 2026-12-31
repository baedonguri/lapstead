/** The cable from the monitor at home. Its plug connects it, by hand or by itself, and until then the screen is dark. */
import * as T from "three";
import { notice } from "./desk.js";
import { mesh, paint, slab } from "./kit.js";
import { LAPTOP } from "./places.js";

const UP = new T.Vector3(0, 1, 0);

export function createCord({ g, screens }, offText, wake) {
  const white = paint("#ffffff", { roughness: 0.4 }),
    cable = mesh(new T.BufferGeometry(), white),
    plug = new T.Group();
  plug.add(
    mesh(slab(0.3, 0.2, 0.7, 0.08, 0.03).rotateY(Math.PI / 2), white, -0.35),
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
  g.add(cable, plug);

  const lap = screens.l.body,
    port = new T.Vector3(LAPTOP.w / 2 + 0.2, 0.1, -0.35).applyAxisAngle(UP, lap.rotation.y).add(lap.position),
    rest = new T.Vector3(-0.9, 0.12, 2.35),
    tip = rest.clone();
  const draw = () => {
    const near = Math.max(0, 1 - tip.distanceTo(port) / 3),
      turn = Math.PI + T.MathUtils.lerp(-0.2, lap.rotation.y, near);
    plug.position.copy(tip);
    plug.rotation.y = turn;
    const back = new T.Vector3(-0.68, 0, 0).applyAxisAngle(UP, turn).add(tip),
      out = new T.Vector3(-0.8, 0, 0.1).applyAxisAngle(UP, turn).add(back);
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
  draw();

  // The dark monitor says why it is dark.
  const why = notice(offText, wake),
    screen = screens.a.node;
  why.position.z = 0.04;
  screen.add(why);
  let lit = 0;

  return {
    grip,
    port,
    rest,
    tip,
    /** `to` is where the pointer holds the plug, if it does. */
    step(now, { isOff, to, ease, still }) {
      const goal = to || (isOff ? rest : port);
      if (tip.distanceToSquared(goal) > 1e-6) {
        tip.lerp(goal, ease(to ? 40 : 9));
        draw();
      }
      lit += ((isOff ? 0 : 1) - lit) * ease(8);
      screen.on.material.opacity = lit;
      why.material.opacity = 1 - lit;
      why.visible = lit < 0.99;
      const pulse = (now / 1700) % 1;
      ring.visible = isOff;
      ring.scale.setScalar(still ? 1 : 0.7 + pulse * 0.8);
      ring.material.opacity = still ? 0.8 : (1 - pulse) * 0.9;
    },
  };
}
