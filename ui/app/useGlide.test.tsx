// @vitest-environment jsdom
import { cleanup, render } from "@testing-library/react";
import { useRef } from "react";
import { afterEach, beforeAll, expect, test, vi } from "vitest";
import { useGlide } from "./useGlide";

type Box = [x: number, y: number, w: number];
type Part = { display?: string; on?: string; box: Box };
const boxed = (box: Box) => ({ "data-box": box.join() });
const moves = new Map<Element, string>();

function View({ view, parts, caption = [0, 0, 0] }: { view: string; parts: Part[]; caption?: Box }) {
  const map = useRef<HTMLDivElement>(null);
  useGlide(map, "home", view);
  return (
    <div>
      <i data-under="caption" data-testid="caption" {...boxed(caption)} />
      {/* As in the app: windows and displays have a map each, the lists at the sides change nothing but the room. */}
      <div ref={map} key={view.split(" ")[0]}>
        {parts.map((p) => (
          <i
            key={p.display ?? `on ${p.on}`}
            data-testid={p.display ?? `on ${p.on}`}
            data-display={p.display}
            data-on={p.on}
            {...boxed(p.box)}
          />
        ))}
      </div>
    </div>
  );
}

beforeAll(() => {
  // jsdom has no layout and no animations.
  window.matchMedia = () => ({ matches: false }) as MediaQueryList;
  HTMLElement.prototype.getBoundingClientRect = function () {
    const [x, y, w] = (this.dataset.box ?? "0,0,0").split(",").map(Number) as Box;
    return new DOMRect(x, y, w, w);
  };
  HTMLElement.prototype.animate = function (frames) {
    const [{ transform }] = frames as [Keyframe];
    if (transform) moves.set(this, transform as string);
    return {} as Animation;
  };
});
afterEach(() => {
  cleanup();
  moves.clear();
});

test("a window starts from its place on its display when the view changes, and both move as one", () => {
  const { rerender, getByTestId } = render(
    <View
      view="arrange"
      parts={[
        { display: "a", box: [100, 100, 200] },
        { display: "b", box: [300, 100, 100] },
      ]}
    />,
  );
  // Twice the size, and with a gap between the displays that was not there before.
  const parts: Part[] = [
    { display: "a", box: [0, 0, 400] },
    { display: "b", box: [450, 0, 200] },
    { on: "b", box: [550, 100, 100] },
  ];
  rerender(<View view="show all" parts={parts} />);
  expect(moves.get(getByTestId("b"))).toBe("translate(-150px, 100px) scale(0.5)");
  // On b it stands half way in: at 350, 150 to begin with.
  expect(moves.get(getByTestId("on b"))).toBe("translate(-200px, 50px) scale(0.5)");

  // The same view again is not a change.
  moves.clear();
  rerender(<View view="show all" parts={parts} />);
  expect(moves.size).toBe(0);
});

test("the caption stays under the displays while they move", () => {
  const { rerender, getByTestId } = render(
    <View view="show closed" parts={[{ display: "a", box: [0, 100, 400] }]} caption={[0, 500, 800]} />,
  );
  rerender(<View view="show open" parts={[{ display: "a", box: [0, 200, 200] }]} caption={[0, 400, 600]} />);
  // Both start where the display ended and the caption began: at 500.
  expect(moves.get(getByTestId("a"))).toBe("translate(0px, -100px) scale(2)");
  expect(moves.get(getByTestId("caption"))).toBe("translate(100px, 100px)");
});

test("a change in the middle of a movement ends it before the new place is measured", () => {
  let isMoving = true;
  const cancel = vi.fn<() => void>(() => void (isMoving = false));
  HTMLElement.prototype.getAnimations = () => (isMoving ? [{ id: "glide", cancel } as unknown as Animation] : []);
  const at = (w: number): Part[] => [{ display: "a", box: [0, 0, w] }];
  const { rerender } = render(<View view="show closed" parts={at(400)} />);
  expect(cancel).not.toHaveBeenCalled();
  rerender(<View view="show open" parts={at(200)} />);
  expect(cancel).toHaveBeenCalled();
});
