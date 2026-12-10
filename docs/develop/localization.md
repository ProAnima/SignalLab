---
title: Localization
---

# Localization: languages of the interface

Status: 2026-12-10. The languages are the studio's set, ProAnima Brand
`standard.languages`, in its order and under its codes: Russian (`ru`), English
(`en`, the source), German (`de`), French (`fr`), Spanish (`es`), Portuguese of
Brazil (`pt-BR`), Simplified Chinese (`zh-Hans`), Japanese (`ja`), Korean (`ko`),
Hindi (`hi`) and Arabic (`ar`, right to left). A language joins the set in the
brand first.

Everything a person reads in Signal Lab comes from one dictionary per language.
This page says where texts live, how they are written, what is checked, how
to add a language, and how the documentation follows the interface.

## 1. Where texts live {#where}

| What | Where |
|---|---|
| Every text of the interface | `src/lib/locales/en.ts` — the source; it defines the `Dict` type |
| A translation | `src/lib/locales/<code>.ts`, typed `Dict`: a missing or unknown key is a compile error |
| The list of languages | `src/lib/locales/index.ts` — `LOCALES`: code, own name, two letters, direction, number tag, dictionary |
| The switch | `src/components/LanguageMenu.tsx` — the header's flag and letters, opening the list: *Same as system*, then every language; flags in `src/lib/flags.ts` |
| The studio's shared strings | `src/brand/l10n/proanima-common.<code>.json` (copied from the brand by `scripts/brand-assets.py`): a key of theirs the interface uses is in every dictionary exactly as the brand writes it — `node scripts/brand-strings.mjs --write` sets them, a test fails on any other text. A better wording goes into the brand, never here |
| Right to left | `<html dir>` (`lib/i18n.tsx`), logical CSS (`margin-inline-start`, …), `src/styles/rtl.css` for what stays left to right |
| Filling in a text | `src/lib/translate.ts` — placeholders, plurals, numbers; pure and tested |
| The current language | `src/lib/i18n.tsx` — `useT()`, `useI18n()`, the saved choice and detection |
| Engine failures | the engine reports a code (`EngineError`), the dictionary has `err.<code>` |
| Starter signals | the engine writes them on first run; the interface renames them by id (`seed.<id>.name`, `.note`) |
| The server's sign-in page | `server/src/routes.rs` (`LoginText`), chosen by `Accept-Language` |
| The command line | `cli/build.rs` embeds every dictionary; `cli/src/i18n.rs` has each language's plural rules and number style (`Lang`) |
| The installer | `src-tauri/tauri.conf.json`, `nsis.languages`: NSIS's and Tauri's translations, picked from the system or the selector; ours where they lack one (`customLanguageFiles`): Tauri's messages in Hindi (`installer/Hindi.nsh`), and in Korean the page that asks who to install for, which NSIS has only in English (`installer/Korean.nsh`, Tauri's Korean and those five) |
| The documentation | `docs/<code>/` — every page in that language (§5); what the site itself says in `docs/.vitepress/i18n.ts` |

The language is the setting `language` (the studio's shared key; `system`, the
default, or a code), otherwise the first of the system's languages
(`navigator.languages`) the set has, matched by the brand's own picker
(`pickLanguage` in `src/brand/pa-lang.js`: code, alias, base language, so `pt-PT`
gives `pt-BR` and `zh-TW` gives `zh-Hans`), otherwise English (`src/lib/language.ts`).
1.x's `signal-lab.lang` moves to `language` once, `pt` and `zh` read as the new
codes. While it is `system`, a change of the system's language applies at once. Switching re-renders everything at once:
console lines and failures are stored as a key with values, never as finished
text.

The switch in the header shows the current language's flag and letters; it opens
the list of every language by its flag and its own name (*Deutsch*, *日本語*) —
the name someone who reads that language looks for, whatever the page is in now,
so the list is the same in every language; a translated name and the letters
beside it would only repeat it. The arrows, Home and End move in it, a letter
jumps to the next language that starts with it (its own name, its letters, or its
name in the current language or in English, from `Intl.DisplayNames`: "g" finds
Deutsch), Enter chooses, Escape closes. Flags are pictures beside a name (`alt=""`): English is
shown with the United Kingdom's flag, Portuguese with Brazil's, Arabic with Saudi
Arabia's; Spain's is its civil flag (the one with the arms weighs 80 KB). The
flags are from flag-icons (MIT).

**Right to left.** Arabic sets `<html dir="rtl">`: the page mirrors — sidebar on
the right, the panes and rows in reading order — because the stylesheet uses
inline-start/end, never a fixed side, where a side follows the reading. What is
data stays left to right (`styles/rtl.css`): the experiment canvas (its wires run
from outputs on the right to inputs on the left), hex dumps and code; a field
shows what is typed in it the way it reads (`unicode-bidi: plaintext` — an Arabic
name right to left, an address left to right). A vertical pane handle sizes the
pane on its left there, so the drag and the arrow keys turn round
(`Splitter`). Numbers in Arabic are written in Latin digits (`intl:
"ar-u-nu-latn"`), as the ports, addresses and values beside them are.

**Letter spacing.** The small caps labels are spaced out in Latin and Cyrillic.
Arabic letters join and Devanagari's hang from one headstroke, so spacing tears
them apart; Chinese, Japanese and Korean have no capitals to set off. In those
five no element gets any (`styles/rtl.css`, by `:lang()`).

## 2. Writing a text {#writing}

- **One key per thing a person reads**, named by screen: `osc.*`, `mq.*`,
  `ins.*`, `sig.*`, `exp.*`; shared ones under `common.*`, units under `unit.*`,
  engine failures under `err.*`, node fields under `field.*`.
- **Values are placeholders**, never glued on: `"sent {address} → {target}"`.
  `{name}` is the value exactly as given — ports and ids stay as they are; a
  grouped number is passed already formatted (`fmtNum(n)`).
- **Counts are plurals**, in the ICU form:
  `{n, plural, one {# signal} other {# signals}}`. `#` is the number written the
  language's way. Each language lists the forms its rules have — English `one`,
  `other`; Russian `one`, `few`, `many`, `other` (`other` covers fractions);
  `=0 {…}` gives an exact value its own text. Pass the number itself, not
  `fmtNum(n)`. A label of the form `"Topics: {n}"` needs no plural.
- **Help goes in a tooltip**: a `…Hint` key shown through `data-tip` on the
  control or its label ([CLAUDE.md](https://github.com/ProAnima/SignalLab/blob/main/CLAUDE.md),
  "No explanatory captions on screen").
- **Numbers and sizes** go through `fmtNum` / `fmtBytes` (`src/lib/format.ts`),
  which follow the current language — grouping, decimal sign, `unit.*` names.
  Times in the console and the timeline are `HH:MM:SS`, the same everywhere.
- **Protocol words stay**: OSC, QoS, retain, URL, TTL, hex — and what the
  Inspector decodes from the wire.

## 3. What is checked {#checks}

`npm run check` runs all of these but the tour's; CI runs it, and the tour, on Windows
and Linux.

| Check | Where |
|---|---|
| The languages are the brand's set, in its order, under its codes and own names | `tests/i18n.test.mjs` |
| The studio's shared strings read as the brand writes them | `tests/i18n.test.mjs` (`scripts/brand-strings.mjs`) |
| Every language has every key and no other | `tsc` (`Dict`) and `tests/i18n.test.mjs` |
| Every text asks for the same values as English, plurals included | `tests/i18n.test.mjs` |
| Every plural has `other` and every form the language's rules need, and no form they do not have | `tests/i18n.test.mjs` |
| Every key the code names by a literal exists | `tests/i18n.test.mjs` |
| Every engine code has an `err.<code>` text, and no text is left without a code | `engine/src/error.rs` (test) |
| The starter set in the engine and its texts agree | `tests/i18n.test.mjs` |
| The sign-in page follows `Accept-Language` | `server/tests/server.rs` |
| No English left on any screen in Russian, frame and bottom panel included | the e2e tour, step `russian` |
| …nor in any other language; the menu lists each with its flag; Arabic mirrors the page and keeps the canvas left to right; nothing wider than the window | the e2e tour, step `languages` |
| Every tooltip is in each language (its script, for one that has its own) | `tests/tooltip.test.mjs` |
| The command line's plural rules and numbers equal `Intl`'s, and it has every language of `LOCALES` | `cli/src/i18n.rs` (tests) |
| Every language has a sign-in page; Arabic's is right to left | `server/tests/server.rs` |
| The installer has every language | `tests/installer.test.mjs` |
| Every icon button has a tooltip and every field a name | the e2e tour, per screen |
| Every language has every page of the documentation, with the same heading ids, and every text of the site | `tests/docs.test.mjs` |
| Every `[[ui:key]]` in a page is a label of the dictionary | the documentation's build (and `node scripts/docs.mjs lint`) |
| Every screen's documentation page is served in every language | the e2e tour, step `docs` |

## 4. Adding a language {#adding}

0. The language joins the brand's set first (`standard.languages`, with its shared
   strings); `python scripts/brand-assets.py` then brings `pa-lang.js` and
   `src/brand/l10n/` with it.
1. Copy `src/lib/locales/ru.ts` to `src/lib/locales/<code>.ts` (`it`, `tr`, …),
   rename the export, translate every text (`node scripts/brand-strings.mjs --write`
   fills the shared ones). Keep placeholders as they are; write
   the plural forms your language has (`Intl.PluralRules("<code>")
   .resolvedOptions().pluralCategories` lists them).
2. Add one line to `LOCALES` in `src/lib/locales/index.ts`, where the brand's
   order puts it: code, the language's own name as the brand writes it, two
   letters, the dictionary, and `dir: "rtl"` for a
   language read right to left. Detection, `<html lang>`/`dir`, plural rules
   and number formats follow from it.
3. A flag for it in `src/lib/flags.ts`.
4. The command line: the code in `LANGUAGES` (`cli/build.rs`), a `Lang`
   variant, its plural rule and number style in `cli/src/i18n.rs` — the test
   there compares them with `Intl`'s; generate the expected values with Node.
5. A `LoginText` for the server's sign-in page in `server/src/routes.rs`, listed
   in `LOGIN_TEXTS`.
6. NSIS's name for it in `nsis.languages` (`src-tauri/tauri.conf.json`) and in
   `tests/installer.test.mjs`. Then `npm run tauri build -- --bundles nsis`: if
   Tauri has no messages in that language, write them as `Hindi.nsh` does; if
   NSIS warns that a `LangString` *is missing* for it, add those after Tauri's,
   as `Korean.nsh` does. Name the file in `customLanguageFiles`, plain UTF-8 —
   Tauri adds the BOM.
7. The documentation (§5): a folder `docs/<code>/` with every page — its
   `index.md` (the start page, `layout: home`) and every page of
   `docs/.vitepress/structure.ts`, translated from English with the same heading
   ids, `[[ui:…]]` labels and code blocks; `develop/` stays English. The site's own
   texts, `TEXT.<code>` in `docs/.vitepress/i18n.ts` (sections, buttons, search,
   the error page's words). Then `npm run docs:dev` and read it.
8. `npm run check`. The tests name every text that is missing, asks for other
   values or lacks a plural form, and every page, heading id or site text the
   documentation lacks in it.
9. `npm run e2e`: the `languages` step visits every screen in it and the `docs`
   step fetches every screen's page in it; look at the screenshots in
   `artifacts/e2e/` for texts that do not fit.

## 5. The documentation {#docs}

The documentation (`docs/`, VitePress) is written in English and translated into
every language of the interface; the pages for contributors, `docs/develop/`,
are English only. How pages are written: [Writing the documentation](writing-docs.md).

| What | Where |
| --- | --- |
| A page in English, the source | `docs/<section>/<page>.md` |
| The same page in another language | `docs/<folder>/<section>/<page>.md`, with the same heading ids (`{#id}`), so links and the app's <kbd>F1</kbd> work in every language. The folder, which is also the page's address, is the language's code, apart from `pt-BR` and `zh-Hans`: they stay in `pt/` and `zh/`, where they were published before the codes changed, so saved links keep working (`docsFolderOf`, `src/lib/locales/codes.ts`); their pages still say `lang="pt-BR"` and `lang="zh-Hans"` |
| The pages, in order; which page <kbd>F1</kbd> opens on each screen | `docs/.vitepress/structure.ts` (`SECTIONS`; `SCREEN_PAGES` from `src/lib/docs.ts`) |
| The site's languages | `docs/.vitepress/config.mts`, from `LOCALES`: the name in the language menu, `lang`, and `dir` — Arabic's pages read right to left (`docs/.vitepress/theme/custom.css` keeps code left to right) |
| What the site itself says | `docs/.vitepress/i18n.ts`, `TEXT`: section names, the theme's buttons, the search, the error page's words |
| Names from the interface | `[[ui:key]]` in a page, replaced at build time with that key's text in the page's language (`docs/.vitepress/ui-labels.ts`): a page names a button exactly as the app shows it there, and a key that is renamed or removed, or has values to fill in, fails the build |
| Error messages | `reference/errors.md` in every language, written from the dictionaries' `err.*` and `field.*` texts by `node scripts/docs.mjs generate` before every build — never by hand, not in git |
| The search | words cut by `Intl.Segmenter` (`docs/.vitepress/tokenize.ts`), so Chinese and Japanese, which have no spaces, are found by a word |
| The first visit | the start page turns once to the reader's language when the site has it (`docs/.vitepress/theme/index.ts`), matched as the app matches it |

A page that changes in English changes in every language in the same commit; the
tests fail on a language that lacks a page, a heading id, a label or a code block
of the English page.

## 6. Not translated, on purpose {#not-translated}

- **Documents a person made**: signal names, notes, folders, experiments. The
  starter set is translated once, when it is created, and is theirs afterwards.
- **What the system says**: the operating system's or a library's own text
  arrives as the `detail` of a failure and is shown folded, as it is.
- **The wire**: Inspector summaries and verdicts are protocol notation.
- **Logs on a server**: `tracing` output and job labels in them are English for
  whoever reads the server's logs.
- **The contributors' pages**: `docs/develop/` is English; in another language
  the sidebar marks the section so.
- **The license**: `LICENSE` is MIT, in English — the text that is legally the
  license; the About dialog names it. MIT asks for no acceptance, so neither
  the installer nor the app shows an agreement to accept.
