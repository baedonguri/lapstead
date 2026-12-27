import { expect, test } from "vitest";
import type { LayoutView, MonitorView } from "../bridge";
import { setups } from "./setups";
import { strings } from "./strings";

const at = { x: 0, y: 0, w: 100, h: 100 };
const monitors = (...keys: string[]): MonitorView[] => keys.map((key) => ({ key, name: key, frame: at, visible: at }));
const layout = (id: string, ...keys: string[]) => ({ id, name: id, monitors: monitors(...keys) }) as LayoutView;

test("a set of displays is offered once, and never the layout's own", () => {
  const layouts = [layout("home", "a", "b"), layout("office", "c"), layout("meeting", "c"), layout("new")];
  const offered = (own: MonitorView[]) =>
    setups(strings.en, own, monitors("b", "a"), layouts).map((s) => [s.key, s.live]);
  expect(offered([])).toEqual([
    ["connected", true],
    ["office", false],
  ]);
  expect(offered(monitors("a", "b"))).toEqual([["office", false]]);
  expect(offered(monitors("c"))).toEqual([["connected", true]]);
});
