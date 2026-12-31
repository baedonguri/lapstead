import { useEffect, useState } from "react";
import type { Desk } from "../bridge";

/** Whether macOS opens the app at login, read again whenever the settings open. System Settings can change it too. */
export function useLogin(desk: Desk, open: boolean) {
  const [on, setOn] = useState<boolean | null>(false);
  const [failed, setFailed] = useState<unknown>(null);
  /** Answers with what macOS says, and with nothing when it refuses. */
  const read = (answer: Promise<boolean | null>) =>
    answer.then(
      (now) => {
        setOn(now);
        setFailed(null);
        return now;
      },
      (error: unknown) => {
        setFailed(error);
        return undefined;
      },
    );
  useEffect(() => {
    if (open) void read(desk.opensAtLogin());
  }, [desk, open]);
  return { on, failed, change: (next: boolean) => read(desk.setOpensAtLogin(next)) };
}
