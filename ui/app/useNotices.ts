import { useEffect, useState } from "react";
import type { Desk, Notices } from "../bridge";

/**
 * Whether the system shows the notifications of this app, without which it can't ask anything. Read again whenever
 * the person comes back to the window, because only the settings of the system change it.
 */
export function useNotices(desk: Desk) {
  const [notices, setNotices] = useState<Notices>("allowed");
  // Without an answer nobody is told that something is wrong.
  const read = (answer: Promise<Notices>) => answer.then(setNotices, () => {});
  useEffect(() => {
    const look = () => void read(desk.notices());
    look();
    addEventListener("focus", look);
    return () => removeEventListener("focus", look);
  }, [desk]);
  return { areOff: notices === "denied", ask: () => void read(desk.askForNotices()) };
}
