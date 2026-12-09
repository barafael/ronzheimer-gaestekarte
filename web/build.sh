#!/usr/bin/env bash
# Baut die Gästekarte nach dist/. Vorher den Datensatz ausstellen (python3 export.py), damit
# public/data/ den aktuellen Stand der Datenbank enthält.
set -euo pipefail

cd "$(dirname "$0")"

if ! command -v trunk >/dev/null; then
  echo "trunk fehlt: cargo install trunk --locked" >&2
  exit 1
fi

# Cache-Buster für Worker und Datensatz: der Inhalts-Hash aus manifest.json.
VERSION=$(python3 -c 'import json;print(json.load(open("crates/rzapp/public/data/manifest.json"))["version"])')
export RZ_BUILD="$VERSION"

# GitHub Pages liefert die Seite unter /<repo>/, lokal ist "/" richtig. Der Aufrufer kann den
# Pfad über PUBLIC_URL setzen (siehe .github/workflows/pages.yml).
ARGS=(build --release)
if [[ -n "${PUBLIC_URL:-}" ]]; then
  ARGS+=(--public-url "$PUBLIC_URL")
fi

echo "Baue Gästekarte $VERSION …"
(cd crates/rzapp && trunk "${ARGS[@]}")

# Der SurrealDB-Worker wird ohne Symbolnamen ausgeliefert (38 MB -> 26 MB, gzip 8,5 -> 7,3 MB).
# Cargo strippt nur Debuginfo (strip = "debuginfo"), weil strip = true auch die
# target_features-Sektion entfernt, die wasm-bindgen erwartet. Die Namen entfernt danach
# strip_wasm.py byte-genau (wasm-opt würde neu kodieren). Der Worker hat kein SRI-Attribut.
python3 -I strip_wasm.py crates/rzapp/dist/rzworker_bg.wasm

echo
echo "Fertig: crates/rzapp/dist/ (Version $VERSION, PUBLIC_URL=${PUBLIC_URL:-/})"
du -sh crates/rzapp/dist
