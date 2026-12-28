import { de } from "./de";
import { en, type Strings } from "./en";
import { es } from "./es";
import { fr } from "./fr";
import { it } from "./it";
import { ja } from "./ja";
import { ko } from "./ko";
import { zhHans } from "./zh-Hans";
import { zhHant } from "./zh-Hant";

export type { SplitName, Strings, TileName } from "./en";

/** Every language the app speaks. How to add one: docs/languages.md. */
export const strings = { de, en, es, fr, it, ja, ko, "zh-Hans": zhHans, "zh-Hant": zhHant } satisfies Record<
  string,
  Strings
>;
export type Language = keyof typeof strings;
export const languages = Object.keys(strings) as Language[];

/** Each language in its own words, so people find theirs whatever the app is set to. */
export const languageNames: Record<Language, string> = {
  de: "Deutsch",
  en: "English",
  es: "Español",
  fr: "Français",
  it: "Italiano",
  ja: "日本語",
  ko: "한국어",
  "zh-Hans": "简体中文",
  "zh-Hant": "繁體中文",
};

/** The first language of macOS that the app speaks, or English. */
export function systemLanguage(preferred: readonly string[]): Language {
  for (const tag of preferred) {
    const { language, script } = new Intl.Locale(tag).maximize();
    const found = languages.find((l) => l === language || l === `${language}-${script}`);
    if (found) return found;
  }
  return "en";
}

/** English first, then the language of macOS, so most people find theirs without reading the whole list. */
export function languagesFor(preferred: readonly string[]): Language[] {
  return [...new Set<Language>(["en", systemLanguage(preferred), ...languages])];
}
