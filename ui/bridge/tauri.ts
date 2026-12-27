import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { Desk } from "./desk";
import type { AppState } from "./types/AppState";

export const tauriDesk: Desk = {
  getState: () => invoke("get_state"),
  createLayout: (look) => invoke("create_layout", { look }),
  editLayout: (layout, look) => invoke("edit_layout", { layout, look }),
  moveLayout: (layout, to) => invoke("move_layout", { layout, to }),
  setMonitors: (layout, from) => invoke("set_monitors", { layout, from }),
  renameLayout: (layout, name) => invoke("rename_layout", { layout, name }),
  deleteLayout: (layout) => invoke("delete_layout", { layout }),
  pin: (layout, windows) => invoke("pin", { layout, windows }),
  pinAt: (layout, window, rect) => invoke("pin_at", { layout, window, rect }),
  unpin: (layout, pin) => invoke("unpin", { layout, pin }),
  setPinRects: (layout, rects) => invoke("set_pin_rects", { layout, rects }),
  arrange: (layout, origins) => invoke("arrange", { layout, origins }),
  restore: (layout) => invoke("restore", { layout }),
  undo: () => invoke("undo"),
  setArrivals: (arrivals) => invoke("set_arrivals", { arrivals }),
  setMenuWords: (words) => invoke("set_menu_words", { words }),
  opensAtLogin: () => invoke("opens_at_login"),
  setOpensAtLogin: (on) => invoke("set_opens_at_login", { on }),
  openLoginSettings: () => invoke("open_login_settings"),
  async appIcon(bundleId) {
    const png = await invoke<ArrayBuffer>("app_icon", { bundleId });
    return png.byteLength ? URL.createObjectURL(new Blob([png], { type: "image/png" })) : null;
  },
  openAccessSettings: () => invoke("open_access_settings"),
  restart: () => invoke("restart"),
  onState(listener) {
    const stop = listen<AppState>("state", (e) => listener(e.payload));
    return () => void stop.then((f) => f());
  },
};
