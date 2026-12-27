// @vitest-environment jsdom
import { cleanup, render } from "@testing-library/react";
import { useRef } from "react";
import { afterEach, beforeAll, expect, test } from "vitest";
import { useGlide } from "./useGlide";

type Box = [x: number, y: number, w: number];
type Part = { display?: string; on?: string; box: Box };
const moves = new Map<Element, string>();

function View({ view, parts }: { view: string; parts: Part[] }) {
  const map = useRef<HTMLDivElement>(null);
  useGlide(map, "home", view);
  return (
    <div ref={map} key={view}>
      {parts.map((p) => (
        <i
          key={p.display ?? `on ${p.on}`}
          data-testid={p.display ?? `on ${p.on}`}
          data-display={p.display}
          data-on={p.on}
          data-box={p.box.join()}
        />
      ))}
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
