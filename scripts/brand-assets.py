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
  src/brand/pa-lang.js           the studio's languages and how an app picks one (lib/locales, lib/i18n)
  src/brand/pa-sound.js          the brand's sounds, rendered in the webview (lib/system.tsx)
  src/brand/status/              the taskbar marks for a run's outcome (live.svg, error.svg, drawn by the webview)
  src/brand/standard.json        the product standard's shared names (settings sections and keys), for the tests
  src/brand/l10n/                the shared strings in every language (proanima-common.<code>.json):
                                 the dictionaries carry them as they are (scripts/brand-strings.mjs, a test)
  src/brand/LICENSE-lucide.txt   their licence (ISC; the icons from Feather, MIT), also public/licenses/lucide.txt
  src/brand/fonts/               Inter, Sora, JetBrains Mono and their licences (also in public/licenses/)
  src/brand/brand.json           the version and date of the brand the copy was taken from
  src-tauri/icons/               the app icon: PNG sizes, icon.ico, icon.icns

Run scripts/gen-installer-art.py afterwards: the installers' pictures are drawn
from icons/icon-1024.png and the fonts copied here. No third-party packages.
"""
import json
import shutil
import sys
from pathlib import Path

root = Path(__file__).resolve().parent.parent
brand = Path(sys.argv[1]) if len(sys.argv) > 1 else root.parent / "proanima-brand"
if not (brand / "dist/css/proanima.css").exists():
    raise SystemExit(f"no ProAnima Brand package at {brand}")

PRODUCT = "signal-lab"
ui = root / "src" / "brand"
icons = root / "src-tauri" / "icons"
(ui / "fonts").mkdir(parents=True, exist_ok=True)

shutil.copyfile(brand / "dist/css/proanima.css", ui / "proanima.css")
shutil.copyfile(brand / f"icons/products/{PRODUCT}.svg", ui / f"{PRODUCT}.svg")
shutil.copyfile(brand / f"icons/products/{PRODUCT}-small.svg", ui / f"{PRODUCT}-small.svg")
shutil.copyfile(brand / f"icons/products/{PRODUCT}-small.svg", root / "public" / "favicon.svg")
shutil.copyfile(brand / "logo/pa-mark-themed.svg", ui / "pa-mark.svg")

# The icons and their licence. The licence also goes to public/, so every build of the
# interface (the app, the server's page) carries it next to the icons it draws.
for name in ("pa-icons.js", "pa-icons.d.ts", "pa-lang.js", "pa-sound.js"):
    shutil.copyfile(brand / "dist/web" / name, ui / name)
# The marks on the taskbar button for a run's outcome (lib/system.tsx).
(ui / "status").mkdir(exist_ok=True)
for state in ("live", "error"):
    shutil.copyfile(brand / "icons/status/overlay" / f"{state}.svg", ui / "status" / f"{state}.svg")
# The standard's shared names (sections, setting keys, events): the tests hold the code to them.
shutil.copyfile(brand / "dist/json/standard.json", ui / "standard.json")
(ui / "l10n").mkdir(exist_ok=True)
for file in sorted((brand / "dist/l10n").glob("*.json")):
    shutil.copyfile(file, ui / "l10n" / file.name)
shutil.copyfile(brand / "vendor/lucide/LICENSE", ui / "LICENSE-lucide.txt")
(root / "public" / "licenses").mkdir(exist_ok=True)
shutil.copyfile(brand / "vendor/lucide/LICENSE", root / "public" / "licenses" / "lucide.txt")

# file in the package, file here, the copyright line of its licence
FONTS = [
    ("Inter-opsz-wght.ttf", "Inter", "Copyright 2016 The Inter Project Authors (https://github.com/rsms/inter)"),
    ("Sora-wght.ttf", "Sora", "Copyright 2019 The Sora Project Authors (https://github.com/sora-xor/sora-font)"),
    ("JetBrainsMono-wght.ttf", "JetBrainsMono", "Copyright 2020 The JetBrains Mono Project Authors (https://github.com/JetBrains/JetBrainsMono)"),
]
# The SIL Open Font License 1.1 itself: the package's copy without its first (copyright) line.
ofl = (brand / "fonts/OFL-CormorantGaramond.txt").read_text(encoding="utf-8").split("\n", 1)[1]
for source, name, copyright_line in FONTS:
    shutil.copyfile(brand / "fonts" / source, ui / "fonts" / f"{name}.ttf")
    for folder in (ui / "fonts", root / "public" / "licenses"):
        (folder / f"OFL-{name}.txt").write_text(copyright_line + "\n" + ofl, encoding="utf-8", newline="\n")

# The sizes tauri.conf.json lists, and the 1024 px tile the installers' art is drawn from.
tile = brand / "icons/platform" / PRODUCT
for source, target in ((f"png/{PRODUCT}-32.png", "32x32.png"), (f"png/{PRODUCT}-64.png", "64x64.png"),
                       (f"png/{PRODUCT}-128.png", "128x128.png"), (f"png/{PRODUCT}-256.png", "128x128@2x.png"),
                       (f"png/{PRODUCT}-512.png", "icon.png"), (f"png/{PRODUCT}-1024.png", "icon-1024.png"),
                       (f"{PRODUCT}.ico", "icon.ico"), (f"{PRODUCT}.icns", "icon.icns")):
    shutil.copyfile(tile / source, icons / target)

meta = json.loads((brand / "dist/json/brand.json").read_text(encoding="utf-8"))["meta"]
record = {"name": meta["name"], "version": meta["version"], "date": meta["date"], "product": PRODUCT}
(ui / "brand.json").write_text(json.dumps(record, indent=2) + "\n", encoding="utf-8", newline="\n")
print(f"{meta['name']} {meta['version']}: styles, fonts, marks, icons, languages and shared strings written; now run node scripts/brand-strings.mjs --write and scripts/gen-installer-art.py")
