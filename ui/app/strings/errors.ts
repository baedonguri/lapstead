import type { DeskError } from "../../bridge";

type Detail<Code> = Extract<DeskError, { code: Code }> extends { detail: infer D } ? D : never;

/** A sentence for every reason Rust can give, or a function where a detail belongs in it. */
export type ErrorWords = {
  [Code in DeskError["code"]]: [Detail<Code>] extends [never] ? string : string | ((detail: Detail<Code>) => string);
};

/** What went wrong, in words. Something that isn't from Rust has no translation and is shown as it is. */
export function errorText(words: ErrorWords, error: unknown): string {
  const { code, detail } = Object(error) as { code?: keyof ErrorWords; detail?: never };
  const word = code && words[code];
  return typeof word === "function" ? word(detail!) : (word ?? String(error));
}
