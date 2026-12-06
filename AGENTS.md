# SignalLab: notes for agents

The working rules of this repository are in `CLAUDE.md`.

## Brand and themes

The look of this product comes from ProAnima Brand: https://github.com/ProAnima/proanima-brand (local checkout `../proanima-brand`; the repository is private). It is the single source of colours, palettes and themes, fonts, motion, icons, product names and copy rules. Read its `AGENTS.md` and `design-system/project/README.md` before changing the interface.

- Product in the brand: `signal-lab` (Signal Lab), line Systems, accent `#3CEABF`.
- Palettes from the brand catalogue (`palettes` in `tokens/tokens.json`): **proanima**; the default is in bold. Modes: dark.
- In the code on 6 December 2026: one own dark theme in `src/styles/tokens.css`; nothing is taken from the brand yet.
- Rule: a colour, palette, font, duration or icon changes in the brand first; this repository then takes the generated files from `dist/`. Do not add a palette or a theme here.

## Product standard

What works the same way in every product of the studio, whatever its design, is set by the `standard` group of ProAnima Brand: https://github.com/ProAnima/proanima-brand. The checklist of this product is `../proanima-brand/dist/standard/signal-lab.md` (the rules by area and the state of the code, in Russian); it is generated from the brand tokens.

- Product: `signal-lab` (Signal Lab). Kind: desktop app. Model: open source. Id in ProAnima Hub: `signal-lab`.
- Applies here: localization (required), statistics and consent (required), feedback (required), cross-promotion (recommended), updates (required), about and legal (required), settings and first run (required). Does not apply: paywall and licence.
- State of the code on 6 December 2026: localization — partly; statistics and consent — partly; feedback — follows the standard; cross-promotion — not used here; updates — partly; about and legal — partly; settings and first run — own solution. The checklist says what exactly is in the code.
- Shared names (setting keys, statistics events, licence states, Hub routes) are in `dist/json/standard.json` of the brand and in the constants of the platform files; shared strings in Russian and English are in `dist/l10n/proanima-common.*.json`.
- Rule: a shared setting, a statistics event or a shared string is added to the brand first. Statistics goes only to ProAnima Hub and only after consent; feedback goes through the Hub. When this code changes in one of the areas, update the product's row in `standard.products` of the brand.
