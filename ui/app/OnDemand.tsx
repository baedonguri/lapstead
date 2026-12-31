import { lazy, Suspense, useState, type ReactNode } from "react";

// Dialogs that open now and then. The code of each is loaded when it opens for the first time, so that starting the
// app doesn't have to read it.

export const PictureDialog = lazy(async () => ({ default: (await import("./PictureDialog")).PictureDialog }));
export const ReceivedDialog = lazy(async () => ({ default: (await import("./ReceivedDialog")).ReceivedDialog }));
export const SettingsDialog = lazy(async () => ({ default: (await import("./SettingsDialog")).SettingsDialog }));
export const WelcomeSteps = lazy(async () => ({ default: (await import("./WelcomeSteps")).WelcomeSteps }));

/** Leaves its dialog out until it opens for the first time. After that the dialog stays, so it can fade when it closes. */
export function OnDemand({ open, children }: { open: boolean; children: ReactNode }) {
  const [wasOpen, setWasOpen] = useState(open);
  if (open && !wasOpen) setWasOpen(true);
  return wasOpen && <Suspense>{children}</Suspense>;
}
