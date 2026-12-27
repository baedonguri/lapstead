/** What Rust answers with, in English. A part in brackets goes where a translation says $1. */
const ERRORS = {
  nameEmpty: /^Enter a workspace name/,
  nameTaken: /^A workspace named (.+) already exists\.$/,
  noDisplay: /^No display found/,
  noDisplaysInWorkspace: /^Add displays to that workspace first/,
  windowGone: /no longer on screen\.$/,
  notSaved: /^That window's position is no longer saved/,
  badSize: /^That size or position isn't valid/,
  workspaceGone: /^That workspace no longer exists/,
  noAccess: /^Lapstead needs Accessibility access/,
  notConnected: /^The displays in (.+) aren't connected\.$/,
  windowClosed: /^That window is closed/,
  mustTouch: /^Displays must touch/,
  arrangeRefused: /^macOS didn't accept that display/,
  notInstalled: /^That app is not installed/,
  loginRefused: /^macOS didn't change the login/,
  moveRefused: /^The app didn't let the window move/,
  stopped: /^Lapstead stopped working/,
  unreadable: /^layouts\.json could not be read/,
  badVersion: /^layouts\.json has version (\S+),.*/,
  saveFailed: /^Couldn't save workspaces: (.*)/,
};

/** Turns an answer from Rust into another language. One that nobody translated stays in English. */
export const translateErrors = (words: Record<keyof typeof ERRORS, string>) => (e: string) => {
  for (const [name, pattern] of Object.entries(ERRORS)) {
    const found = pattern.exec(e);
    if (found) return words[name as keyof typeof ERRORS].replace("$1", () => found[1] ?? "");
  }
  return e;
};
