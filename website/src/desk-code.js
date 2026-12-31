/**
 * Reads the desk in a link. The bytes are described in crates/core/src/desk_code.rs, which writes them, and both read
 * the same links in their tests. Anybody can make a link, so nothing in it is taken on trust.
 */
export const MARK = "#desk=";

const VERSION = 1;
const MOST = { letters: 4096, displays: 8, apps: 32, windows: 64, id: 155 };
const SHARES = 240;

/** `known` is the text of known_apps.txt. Throws for everything that is no desk. */
export function readDesk(hash, known) {
  const names = known
    .trim()
    .split("\n")
    .map((line) => [line.slice(0, line.indexOf(" ")), line.slice(line.indexOf(" ") + 1)]);
  const bytes = bytesOf(hash);
  let at = 0;
  const need = (isRight) => {
    if (!isRight) throw new Error("This is no desk.");
  };
  const byte = () => {
    need(at < bytes.length);
    return bytes[at++];
  };
  const word = () => byte() * 256 + byte();
  const signed = () => (word() << 16) >> 16;
  const list = (least, most, one) => {
    const count = byte();
    need(count >= least && count <= most);
    return Array.from({ length: count }, one);
  };

  need(byte() === VERSION);
  const displays = list(1, MOST.displays, () => {
    const kind = byte();
    const [x, y, w, h] = [signed(), signed(), word(), word()];
    need(kind <= 1 && [w, h].every((v) => v >= 320 && v <= 16384));
    return { laptop: kind === 1, x, y, w, h };
  });
  const apps = list(0, MOST.apps, () => {
    const number = byte();
    if (number) {
      need(number <= names.length);
      const [id, name] = names[number - 1];
      return { id, name };
    }
    const id = String.fromCharCode(...Array.from({ length: byte() }, byte));
    need(id.length <= MOST.id && /^[\w.-]*[a-z0-9][\w.-]*$/i.test(id));
    const name = names.find(([other]) => other === id)?.[1] ?? id.split(".").findLast(Boolean);
    return { id, name };
  });
  const windows = list(0, MOST.windows, () => {
    const what = byte();
    const [left, top, right, bottom] = [byte(), byte(), byte(), byte()];
    const [display, app] = [what >> 5, apps[what & 31]];
    need(app && display < displays.length && left < right && top < bottom && right <= SHARES && bottom <= SHARES);
    const [x, y, w, h] = [left, top, right - left, bottom - top].map((v) => v / SHARES);
    return { app, display, x, y, w, h };
  });
  need(at === bytes.length && displays.filter((d) => d.laptop).length <= 1);
  return { displays, windows };
}

function bytesOf(hash) {
  const letters = hash.startsWith(MARK) ? hash.slice(MARK.length) : "";
  const text = letters.length <= MOST.letters ? atob(letters.replaceAll("-", "+").replaceAll("_", "/")) : "";
  // Only the one way to write these bytes, as the app does.
  const again = btoa(text).replaceAll("+", "-").replaceAll("/", "_").replaceAll("=", "");
  if (!text || again !== letters) throw new Error("This is no desk.");
  return Uint8Array.from(text, (letter) => letter.charCodeAt(0));
}
