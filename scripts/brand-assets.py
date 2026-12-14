#!/usr/bin/env python3
"""Takes Signal Lab's brand files from the ProAnima Brand package (`proanima-brand/`).

    python scripts/brand-assets.py [path to proanima-brand]      # default: ../proanima-brand

The look of the product is decided in the brand; this repository keeps a copy of
the generated files and records which version it is. Copies, as they are:

  src/brand/proanima.css         tokens: surfaces, text, state colours, the product accent,
                                 the data palette (src/styles/tokens.css maps its names to them)
  src/brand/signal-lab.svg       the product tile (About)
  src/brand/signal-lab-small.svg the same for small sizes (the sidebar), and public/favicon.svg
  src/brand/pa-mark.svg          the studio's mark (About, beside the studio's name)
  src/brand/pa-icons.js, .d.ts   the interface icons: Lucide's drawings as data (components/Icon.tsx draws them)
  src/brand/pa-lang.js, .d.ts    the studio's languages and how an app picks one (lib/locales, lib/i18n)
  src/brand/pa-sound.js, .d.ts   the brand's sounds, rendered in the webview (lib/system.tsx)
  src/brand/status/              the taskbar marks for a run's outcome (live.svg, error.svg, drawn by the webview)
  src/brand/standard.json        the product standard's shared names (settings sections and keys), for the tests
  src/brand/l10n/                the shared strings in every language (proanima-common.<code>.json):
                                 the dictionaries carry them as they are (scripts/brand-strings.mjs, a test)
  src/brand/LICENSE-lucide.txt   their licence (ISC; the icons from Feather, MIT), also public/licenses/lucide.txt
  src/brand/fonts/               Inter, Sora, JetBrains Mono and their licences (also in public/licenses/)
  src/brand/brand.json           the version and date of the brand the copy was taken from
  src-tauri/icons/               the app icon: PNG sizes, icon.ico, icon.icns
  docs/.vitepress/theme/brand.css  the same tokens for the documentation's site, whose theme marks
                                 dark with a class: light on :root, dark under .dark, Signal Lab's accent
  docs/public/icon.png           the tile for the documentation's header and the README (256 px)
  docs/public/favicon.svg        the documentation's tab icon, the small cut like the app's
  docs/public/social.png         the brand's cover for links (og:image, GitHub's social preview), 1200x630

Run scripts/gen-installer-art.py afterwards: the installers' pictures are drawn
from icons/icon-1024.png and the fonts copied here. No third-party packages.
"""
import json
import re
import shutil
import sys
from pathlib import Path

root = Path(__file__).resolve().parent.parent
brand = Path(sys.argv[1]) if len(sys.argv) > 1 else root.parent / "proanima-brand"
if not (brand / "dist/css/proanima.css").exists():
    raise SystemExit(f"no ProAnima Brand package at {brand}")

TEXT = {".css", ".js", ".ts", ".json", ".svg", ".txt", ".md"}


def copy(source, target):
    """A file of the brand, as it is; a text one with LF line ends, as this repository keeps them."""
    source, target = Path(source), Path(target)
    if source.suffix in TEXT:
        target.write_bytes(source.read_bytes().replace(b"\r\n", b"\n"))
    else:
        shutil.copyfile(source, target)


PRODUCT = "signal-lab"
ui = root / "src" / "brand"
icons = root / "src-tauri" / "icons"
(ui / "fonts").mkdir(parents=True, exist_ok=True)

copy(brand / "dist/css/proanima.css", ui / "proanima.css")
copy(brand / f"icons/products/{PRODUCT}.svg", ui / f"{PRODUCT}.svg")
copy(brand / f"icons/products/{PRODUCT}-small.svg", ui / f"{PRODUCT}-small.svg")
copy(brand / f"icons/products/{PRODUCT}-small.svg", root / "public" / "favicon.svg")
copy(brand / "logo/pa-mark-themed.svg", ui / "pa-mark.svg")

# The icons and their licence. The licence also goes to public/, so every build of the
# interface (the app, the server's page) carries it next to the icons it draws.
for name in ("pa-icons.js", "pa-icons.d.ts", "pa-lang.js", "pa-lang.d.ts", "pa-sound.js", "pa-sound.d.ts"):
    copy(brand / "dist/web" / name, ui / name)
# The marks on the taskbar button for a run's outcome (lib/system.tsx).
(ui / "status").mkdir(exist_ok=True)
for state in ("live", "error"):
    copy(brand / "icons/status/overlay" / f"{state}.svg", ui / "status" / f"{state}.svg")
# The standard's shared names (sections, setting keys, events): the tests hold the code to them.
copy(brand / "dist/json/standard.json", ui / "standard.json")
(ui / "l10n").mkdir(exist_ok=True)
for file in sorted((brand / "dist/l10n").glob("*.json")):
    copy(file, ui / "l10n" / file.name)
copy(brand / "vendor/lucide/LICENSE", ui / "LICENSE-lucide.txt")
(root / "public" / "licenses").mkdir(exist_ok=True)
copy(brand / "vendor/lucide/LICENSE", root / "public" / "licenses" / "lucide.txt")

# The fonts and their licences (SIL Open Font License 1.1, each with its own copyright line):
# file in the package, name here. The licences also go to public/, like the icons'.
FONTS = [("Inter-opsz-wght.ttf", "Inter"), ("Sora-wght.ttf", "Sora"), ("JetBrainsMono-wght.ttf", "JetBrainsMono")]
for source, name in FONTS:
    copy(brand / "fonts" / source, ui / "fonts" / f"{name}.ttf")
    for folder in (ui / "fonts", root / "public" / "licenses"):
        copy(brand / "fonts" / f"OFL-{name}.txt", folder / f"OFL-{name}.txt")

# The sizes tauri.conf.json lists, and the 1024 px tile the installers' art is drawn from.
tile = brand / "icons/platform" / PRODUCT
for source, target in ((f"png/{PRODUCT}-32.png", "32x32.png"), (f"png/{PRODUCT}-64.png", "64x64.png"),
                       (f"png/{PRODUCT}-128.png", "128x128.png"), (f"png/{PRODUCT}-256.png", "128x128@2x.png"),
                       (f"png/{PRODUCT}-512.png", "icon.png"), (f"png/{PRODUCT}-1024.png", "icon-1024.png"),
                       (f"{PRODUCT}.ico", "icon.ico"), (f"{PRODUCT}.icns", "icon.icns")):
    copy(tile / source, icons / target)

# The documentation's site (VitePress) says "dark" with a class on <html>, not with the
# brand's data-theme, and a page must not wait for a script to get its colours. So the
# same three blocks of the brand's stylesheet are written under the site's own selectors.
css = (brand / "dist/css/proanima.css").read_text(encoding="utf-8")


def block(selector):
    """The declarations of the first rule with exactly this selector."""
    found = re.search(r"(?:^|\})\s*(?:/\*.*?\*/\s*)*" + re.escape(selector) + r"\s*\{([^}]*)\}", css, re.S)
    if not found:
        raise SystemExit(f"proanima.css has no rule {selector}")
    return found.group(1).strip()


cyrillic = re.search(r"((?:\[lang\|=\"[a-z]+\"\],?\s*)+)\{\s*--pa-font-display:[^}]*\}", css)
if not cyrillic:
    raise SystemExit("proanima.css has no rule for the languages Sora cannot write")
site = [
    f"/* ProAnima Brand {json.loads((brand / 'dist/json/brand.json').read_text(encoding='utf-8'))['meta']['version']}: written by scripts/brand-assets.py from the brand's proanima.css. Do not edit. */",
    "/* The dark theme and everything that does not depend on the theme. */",
    ":root {\n  " + block(":root") + "\n}",
    f"/* {PRODUCT}'s accent. */",
    ":root {\n  " + block(f'[data-product="{PRODUCT}"]') + "\n}",
    "/* The light theme: the site without its .dark class. */",
    ":root:not(.dark) {\n  " + block(':root[data-theme="light"]') + "\n}",
    cyrillic.group(0),
]
(root / "docs/.vitepress/theme/brand.css").write_text("\n".join(site) + "\n", encoding="utf-8", newline="\n")

# The documentation and the README show the same tile; a link to either shows the brand's cover.
docs = root / "docs" / "public"
copy(tile / f"png/{PRODUCT}-256.png", docs / "icon.png")
copy(brand / f"icons/products/{PRODUCT}-small.svg", docs / "favicon.svg")
copy(brand / f"covers/{PRODUCT}/{PRODUCT}-og.png", docs / "social.png")

meta = json.loads((brand / "dist/json/brand.json").read_text(encoding="utf-8"))["meta"]
record = {"name": meta["name"], "version": meta["version"], "date": meta["date"], "product": PRODUCT}
(ui / "brand.json").write_text(json.dumps(record, indent=2) + "\n", encoding="utf-8", newline="\n")
print(f"{meta['name']} {meta['version']}: styles, fonts, marks, icons, covers, languages and shared strings written; now run node scripts/brand-strings.mjs --write and scripts/gen-installer-art.py")
