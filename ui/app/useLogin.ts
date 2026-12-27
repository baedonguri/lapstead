import { useEffect, useState } from "react";
import type { Desk } from "../bridge";

/** Whether macOS opens the app at login, read again whenever the settings open. System Settings can change it too. */
export function useLogin(desk: Desk, open: boolean) {
  const [on, setOn] = useState<boolean | null>(false);
  const [failed, setFailed] = useState("");
  useEffect(() => {
    if (!open) return;
    setFailed("");
    desk.opensAtLogin().then(setOn, (e) => setFailed(String(e)));
  }, [desk, open]);
  const change = (next: boolean) => {
    setFailed("");
    return desk.setOpensAtLogin(next).then(setOn, (e) => setFailed(String(e)));
  };
  return { on, failed, change };
}
