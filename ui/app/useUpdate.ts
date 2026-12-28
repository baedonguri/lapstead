import { useEffect, useRef, useState } from "react";
import type { Reply } from "../bridge";
import type { Basics } from "./useScreen";

/** What is going on, or that the last look found nothing newer. */
type Step = "looking" | "installing" | "latest";

/** Looking for a newer version and installing it, which goes on while the settings are closed. */
export function useUpdate({ desk, takeState, fail }: Basics, open: boolean) {
  const [step, setStep] = useState<Step | null>(null);
  const [failed, setFailed] = useState<unknown>(null);
  const isOpen = useRef(open);
  useEffect(() => {
    isOpen.current = open;
    if (!open) return;
    // What came of it is old news the next time.
    return () => {
      setStep((now) => (now === "latest" ? null : now));
      setFailed(null);
    };
  }, [open]);

  const begin = async (now: Step, request: Promise<Reply>) => {
    setStep(now);
    setFailed(null);
    try {
      await takeState(request);
      setStep("latest");
    } catch (why) {
      setStep(null);
      setFailed(why);
      if (!isOpen.current) fail(why);
    }
  };
  return {
    step,
    failed,
    look: () => void begin("looking", desk.lookForUpdate()),
    install: () => void begin("installing", desk.installUpdate()),
  };
}
