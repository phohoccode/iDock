import type { ResolvedLanguage } from "../types";
import { EN } from "./en";
import type { UiStrings } from "./types";
import { VI } from "./vi";

export type { UiStrings };

export function getStrings(lang: ResolvedLanguage): UiStrings {
  return lang === "en" ? EN : VI;
}
