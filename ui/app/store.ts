import { useState, useSyncExternalStore } from "react";

/** A value that changes many times a second. Only the parts that read it with `useStored` render again. */
export type Store<T> = {
  get: () => T;
  set: (value: T) => void;
  subscribe: (listener: () => void) => () => void;
};

export function createStore<T>(value: T): Store<T> {
  const listeners = new Set<() => void>();
  return {
    get: () => value,
    set: (next) => {
      if (Object.is(next, value)) return;
      value = next;
      listeners.forEach((l) => l());
    },
    subscribe: (listener) => {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
  };
}

/** A store that lives as long as the component. */
export const useStore = <T>(initial: T): Store<T> => useState(() => createStore(initial))[0];

/** What `pick` takes out of the store. As long as that stays the same, nothing renders. */
export const useStored = <T, P>(store: Store<T>, pick: (value: T) => P): P =>
  useSyncExternalStore(store.subscribe, () => pick(store.get()));
