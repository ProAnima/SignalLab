# Third-party notices

Signal Lab is MIT-licensed (`LICENSE`). Its interface ships the following
works by others; each keeps its own licence. The licence texts marked
"shipped" are in `public/licenses/`, so every build of the interface (the
desktop app and the server's page) carries them at `/licenses/`.

| Work | Used for | Licence | Text |
|---|---|---|---|
| [Lucide](https://lucide.dev) 1.88.0, from the ProAnima Brand set | the interface icons (`src/brand/pa-icons.js`, drawn by `src/components/Icon.tsx`) | ISC; the icons that come from Feather, MIT | `src/brand/LICENSE-lucide.txt`, shipped as `lucide.txt` |
| [Inter](https://github.com/rsms/inter) | text | SIL Open Font License 1.1 | `src/brand/fonts/OFL-Inter.txt`, shipped |
| [Sora](https://github.com/sora-xor/sora-font) | headings in Latin scripts | SIL Open Font License 1.1 | `src/brand/fonts/OFL-Sora.txt`, shipped |
| [JetBrains Mono](https://github.com/JetBrains/JetBrainsMono) | addresses, payloads, code | SIL Open Font License 1.1 | `src/brand/fonts/OFL-JetBrainsMono.txt`, shipped |
| [flag-icons](https://github.com/lipis/flag-icons) | the flags in the language menu | MIT | `node_modules/flag-icons/LICENSE` |
| [React](https://react.dev) | the interface | MIT | `node_modules/react/LICENSE` |
| [Tauri](https://tauri.app) API and plugins (opener, process, updater) | the desktop app's bridge | MIT or Apache-2.0 | in each package under `node_modules/@tauri-apps/` |

The icons, the fonts and their licence texts come from ProAnima Brand and are
refreshed with `python scripts/brand-assets.py`; do not edit them here.

The engine's Rust crates are listed in `Cargo.lock`; their licences
are in each crate and are not repeated here.
