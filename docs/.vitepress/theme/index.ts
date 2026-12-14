import MiniSearch from "minisearch";
import type { Theme } from "vitepress";
// Without VitePress's own copy of Inter: the fonts are the brand's files (custom.css).
import DefaultTheme from "vitepress/theme-without-fonts";
import { docsFolderOf, matchLanguage } from "../../../src/lib/locales/codes.ts";
import { tokenize } from "../tokenize";
import "./brand.css";
import "./custom.css";

// The search box reads the index the build wrote with this tokenizer, and its
// queries must be cut into words the same way (see tokenize.ts).
const load = MiniSearch.loadJSON.bind(MiniSearch);
MiniSearch.loadJSON = ((json: string, options: Parameters<typeof MiniSearch.loadJSON>[1]) =>
  load(json, { ...options, tokenize, searchOptions: { ...options?.searchOptions, tokenize } })) as typeof MiniSearch.loadJSON;

const CHECKED = "signal-lab-docs.language-checked";

/**
 * The start page, opened for the first time, in the reader's language when the
 * documentation has it, matched as the app matches it (the brand's
 * `matchLanguage`: `pt-PT` reads Portuguese, `zh-TW` Chinese). Only once: whoever then
 * chooses English stays in English.
 */
function firstVisit() {
  const base = import.meta.env.BASE_URL;
  if (location.pathname !== base && location.pathname !== `${base}index.html`) return;
  try {
    if (localStorage.getItem(CHECKED)) return;
    localStorage.setItem(CHECKED, "1");
  } catch {
    return;
  }
  for (const tag of navigator.languages ?? [navigator.language]) {
    const code = matchLanguage(tag);
    if (!code) continue;
    if (code !== "en") location.replace(`${base}${docsFolderOf(code)}/`);
    return;
  }
}

export default {
  extends: DefaultTheme,
  enhanceApp() {
    if (typeof window !== "undefined") firstVisit();
  },
} satisfies Theme;
