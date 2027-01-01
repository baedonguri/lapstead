import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { Desk } from "./desk";
import type { AppState } from "./types/AppState";

/** No bytes stand for no image. */
const image = (bytes: ArrayBuffer, type: string) =>
  bytes.byteLength ? URL.createObjectURL(new Blob([bytes], { type })) : null;

export const tauriDesk: Desk = {
  system: navigator.userAgent.includes("Windows") ? "windows" : "macos",
  ask: (request) => invoke("ask", { request }),
  setArrivals: (arrivals) => invoke("set_arrivals", { arrivals }),
  setMenuWords: (words) => invoke("set_menu_words", { words }),
  opensAtLogin: () => invoke("opens_at_login"),
  setOpensAtLogin: (on) => invoke("set_opens_at_login", { on }),
  openLoginSettings: () => invoke("open_login_settings"),
  notices: () => invoke("notices"),
  askForNotices: () => invoke("ask_for_notices"),
  openNoticeSettings: () => invoke("open_notice_settings"),
  async appIcon(bundleId, size) {
    return image(await invoke("app_icon", { bundleId, size }), "image/png");
  },
  choosePicture: () => invoke("choose_picture"),
  async smallPicture(file) {
    return image(await invoke("small_picture", { file }), "image/jpeg");
  },
  copyPicture: async (png) => invoke("copy_picture", await png.arrayBuffer()),
  copyText: (text) => invoke("copy_text", { text }),
  savePicture: async (png) => invoke("save_picture", await png.arrayBuffer()),
  openAccessSettings: () => invoke("open_access_settings"),
  showLayoutsFile: () => invoke("show_layouts_file"),
  lookForUpdate: () => invoke("look_for_update"),
  installUpdate: () => invoke("install_update"),
  openDownloadPage: () => invoke("open_download_page"),
  restart: () => invoke("restart"),
  onLetGo(listener) {
    const stop = listen("let-go", listener);
    return () => void stop.then((f) => f());
  },
  onState(listener) {
    const stop = listen<AppState>("state", (e) => listener(e.payload));
    return () => void stop.then((f) => f());
  },
  onLink(listener) {
    let isStopped = false;
    const take = async () => {
      const link = isStopped ? null : await invoke<string | null>("take_link");
      if (link !== null) listener(link);
    };
    const stop = listen("link", () => void take());
    // The one that started the app came before anybody listened.
    void stop.then(take);
    return () => {
      isStopped = true;
      void stop.then((f) => f());
    };
  },
};
