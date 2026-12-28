// @vitest-environment jsdom
import { cleanup, fireEvent, render } from "@testing-library/react";
import { useRef } from "react";
import { afterEach, beforeAll, expect, test, vi } from "vitest";
import { useMapDrag } from "./useMapDrag";

const area = { x: 0, y: 0, w: 1000, h: 1000 };
const monitors = [{ key: "m", name: "M", frame: area, visible: area }];
const commit = vi.fn<() => Promise<void>>(async () => {});

function Map({ windows }: { windows: string[] }) {
  const map = useRef<HTMLDivElement>(null);
  const exists = (key: string) => windows.includes(key);
  const { start, move, end } = useMapDrag({
    map,
    area,
    monitors,
    snapping: false,
    exists,
    others: () => [],
    commit,
    onClick: () => {},
  });
  return (
    <div ref={map}>
      {windows.map((key) => (
        <i
          key={key}
          data-testid={key}
          onPointerDown={(e) => start(e, key, { x: 100, y: 100, w: 300, h: 300 })}
          onPointerMove={move}
          onPointerUp={end}
        />
      ))}
    </div>
  );
}

beforeAll(() => {
  // jsdom has no pointer capture and no layout.
  HTMLElement.prototype.setPointerCapture = () => {};
  HTMLElement.prototype.getBoundingClientRect = () => new DOMRect(0, 0, 1000, 1000);
});
afterEach(() => {
  cleanup();
  commit.mockClear();
});

const press = (el: Element) =>
  fireEvent.pointerDown(el, { pointerId: 1, button: 0, buttons: 1, clientX: 150, clientY: 150 });
const drag = (el: Element, buttons: number) =>
  fireEvent.pointerMove(el, { pointerId: 1, buttons, clientX: 250, clientY: 200 });
const release = (el: Element) => fireEvent.pointerUp(el, { pointerId: 1, button: 0, clientX: 250, clientY: 200 });

test("a drag is sent once, on release", () => {
  const { getByTestId } = render(<Map windows={["a"]} />);
  press(getByTestId("a"));
  drag(getByTestId("a"), 1);
  expect(commit).not.toHaveBeenCalled();
  release(getByTestId("a"));
  expect(commit).toHaveBeenCalledExactlyOnceWith("a", { x: 200, y: 150, w: 300, h: 300 });
});

test("a window that closes while dragged leaves no drag behind", () => {
  const { getByTestId, rerender } = render(<Map windows={["a", "b"]} />);
  press(getByTestId("a"));
  drag(getByTestId("a"), 1);
  rerender(<Map windows={["b"]} />);
  rerender(<Map windows={["a", "b"]} />);
  press(getByTestId("b"));
  release(getByTestId("b"));
  expect(commit).not.toHaveBeenCalled();
});

test("moving with no button held never drags", () => {
  const { getByTestId } = render(<Map windows={["a"]} />);
  press(getByTestId("a"));
  drag(getByTestId("a"), 0);
  release(getByTestId("a"));
  expect(commit).not.toHaveBeenCalled();
});
