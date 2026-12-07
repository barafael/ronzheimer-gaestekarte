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

echo
echo "Fertig: crates/rzapp/dist/ (Version $VERSION, PUBLIC_URL=${PUBLIC_URL:-/})"
du -sh crates/rzapp/dist
