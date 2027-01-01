// @vitest-environment jsdom
import { cleanup, fireEvent, render } from "@testing-library/react";
import { afterEach, beforeAll, expect, test, vi } from "vitest";
import { Sortable } from "../design";

const onMove = vi.fn<(from: number, to: number) => Promise<void>>(async () => {});

beforeAll(() => {
  // jsdom has no pointer capture and no layout.
  HTMLElement.prototype.setPointerCapture = () => {};
  Object.defineProperty(HTMLElement.prototype, "offsetHeight", { value: 98 });
});
afterEach(() => {
  cleanup();
  onMove.mockClear();
});

/** Presses the first row and drags it down by one. */
function dragFirst() {
  const { getByText, container } = render(
    <Sortable ids={["a", "b", "c"]} onMove={onMove}>
      {(id) => <p>{id}</p>}
    </Sortable>,
  );
  const row = getByText("a");
  fireEvent.pointerDown(row, { pointerId: 1, button: 0, buttons: 1, clientY: 0 });
  fireEvent.pointerMove(row, { pointerId: 1, buttons: 1, clientY: 100 });
  expect(container.querySelector(".held")).not.toBeNull();
  return { row, container };
}

test("a row goes where it is dropped", () => {
  const { row, container } = dragFirst();
  fireEvent.pointerUp(row, { pointerId: 1, button: 0, clientY: 100 });
  expect(onMove).toHaveBeenCalledExactlyOnceWith(0, 1);
  expect(container.querySelector(".held")).toBeNull();
});

test("a row whose release was missed goes back once the pointer returns", () => {
  const { row, container } = dragFirst();
  fireEvent.pointerMove(row, { pointerId: 1, buttons: 0, clientY: 200 });
  expect(container.querySelector(".held")).toBeNull();
  fireEvent.pointerUp(row, { pointerId: 1, button: 0, clientY: 200 });
  expect(onMove).not.toHaveBeenCalled();
});

test("a click after a missed release moves nothing", () => {
  const { row, container } = dragFirst();
  fireEvent.pointerDown(row, { pointerId: 1, button: 0, buttons: 1, clientY: 200 });
  expect(container.querySelector(".held")).toBeNull();
  fireEvent.pointerUp(row, { pointerId: 1, button: 0, clientY: 200 });
  expect(onMove).not.toHaveBeenCalled();
});
