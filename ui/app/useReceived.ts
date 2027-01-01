import { useEffect, useEffectEvent, useState } from "react";
import type { DeskError, ReceivedDesk } from "../bridge";
import { abilitiesOf } from "./abilities";
import { readCode } from "./qr";
import { IN_PICTURE } from "./useIcons";
import type { Basics } from "./useScreen";

/** A desk somebody else made. Until the person adds it, it is only something to look at. */
export type Received = {
  link: string;
  desk: ReceivedDesk;
  /** The icons of its apps by bundle ID, without those that are not installed. */
  icons: Record<string, string>;
};

/** While a file is held over the window, the browser says so many times a second. After this it is gone, in milliseconds. */
const GONE = 250;

/** Finds the link in a message around it. Whether it is one is for the core to say. */
const LINK = /https:\/\/[^\s#]+#desk=[\w-]+/;

/**
 * Desks of other people. They come as an image that is dropped on the window, pasted or chosen, and as a link that is
 * pasted or opens the app.
 */
export function useReceived({ desk, run, fail }: Basics, inDialog: boolean) {
  const [received, setReceived] = useState<Received | null>(null);
  const [isOver, setIsOver] = useState(false);
  const canReceive = abilitiesOf(desk.system).desks;

  const readLink = async (link: string) => {
    const found = await run(desk.ask({ type: "readDesk", link }));
    if (!found) return;
    const ids = [...new Set(found.windows.map((w) => w.bundleId))];
    const icons = await Promise.all(ids.map((id) => desk.appIcon(id, IN_PICTURE).catch(() => null)));
    const installed = ids.flatMap((id, i) => (icons[i] ? [[id, icons[i]] as const] : []));
    setReceived({ link, desk: found, icons: Object.fromEntries(installed) });
  };
  const readImage = async (file: Blob) => {
    const link = await readCode(file).catch(() => null);
    if (link === null) return fail({ code: "notADesk" } satisfies DeskError);
    await readLink(link);
  };

  const onDrag = useEffectEvent((e: DragEvent) => {
    if (!e.dataTransfer?.types.includes("Files")) return;
    // Without this the window would open the file in place of the app.
    e.preventDefault();
    e.dataTransfer.dropEffect = inDialog || !canReceive ? "none" : "copy";
    if (!inDialog && canReceive) setIsOver(true);
  });
  const onDrop = useEffectEvent((e: DragEvent) => {
    if (!e.dataTransfer?.types.includes("Files")) return;
    e.preventDefault();
    setIsOver(false);
    const file = e.dataTransfer.files[0];
    if (file && !inDialog && canReceive) void readImage(file);
  });
  const onPaste = useEffectEvent((e: ClipboardEvent) => {
    if (inDialog || !canReceive) return;
    const file = e.clipboardData?.files[0];
    if (file) return void readImage(file);
    if (e.target instanceof HTMLInputElement) return;
    const link = LINK.exec(e.clipboardData?.getData("text") ?? "")?.[0];
    if (link) void readLink(link);
  });
  const onLink = useEffectEvent((link: string) => void readLink(link));
  useEffect(() => desk.onLink((link) => onLink(link)), [desk]);
  useEffect(() => {
    let timer = 0;
    const over = (e: DragEvent) => {
      onDrag(e);
      clearTimeout(timer);
      timer = window.setTimeout(() => setIsOver(false), GONE);
    };
    const drop = (e: DragEvent) => onDrop(e);
    const paste = (e: ClipboardEvent) => onPaste(e);
    window.addEventListener("dragover", over);
    window.addEventListener("drop", drop);
    window.addEventListener("paste", paste);
    return () => {
      clearTimeout(timer);
      window.removeEventListener("dragover", over);
      window.removeEventListener("drop", drop);
      window.removeEventListener("paste", paste);
    };
  }, []);

  // What came while another dialog opened waits until that one closes.
  return { received: inDialog ? null : received, isOver, readImage, close: () => setReceived(null) };
}
