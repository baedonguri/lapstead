/**
 * Takes a window along while it is dragged. The next step waits for the answer to the one before and is the
 * newest place by then, so an app that moves its windows slowly skips steps instead of falling behind.
 */
export function createFollower<T>(move: (to: T, goesOn: boolean) => Promise<unknown>) {
  let next: T | null = null;
  let steps: Promise<void> | null = null;
  const run = async () => {
    while (next !== null) {
      const to = next;
      next = null;
      // A step that failed is no news: the last one says so.
      await move(to, true).catch(() => {});
    }
    steps = null;
  };
  return {
    follow: (to: T) => {
      next = to;
      steps ??= run();
    },
    /** The end of the drag. */
    land: async (to: T) => {
      next = null;
      await steps;
      return move(to, false);
    },
  };
}
