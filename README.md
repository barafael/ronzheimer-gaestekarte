# Ronzheimer-Gästekarte

Die Gäste des Podcasts von Paul Ronzheimer und Filipp Piatov als dreidimensionale Punktwolke —
links–rechts, liberal–autoritär, kollektivistisch–individualistisch — mit Personendossiers,
Filtern und einem SurrealQL-Notizbuch.

**Website:** <https://barafael.github.io/ronzheimer-gaestekarte/>

Die Seite ist statisch: SurrealDB 3.3 läuft als WebAssembly in einem Web-Worker, lädt den Korpus
beim Aufruf aus `web/crates/rzapp/public/data/` und wird danach schreibgeschützt versiegelt.
Abfragen verlassen den Browser nicht.

## Inhalt

- `web/` — Leptos-Frontend, Worker, Datensatz-Export und nativer Check
  (Details in [`web/README.md`](web/README.md))
- `db/ronzheimer.db/` — SurrealDB-Snapshot der Recherche
- `schema.surql` — Schema mit Lese-Rechten für Gäste
- `research/`, `feed/`, `*.md` — Quellen, Folgen und Einordnungen der Recherche
- `*.py` — Import-, Merge- und Export-Skripte

## Lokal bauen

```bash
# Datenbank starten (nur für den Export nötig)
docker start ronzheimer-surrealdb

python3 web/export.py
web/build.sh

# nativer Check: laden, versiegeln, Beispielabfragen, Schreibschutz
(cd web && cargo run -p rzcheck --release)
```

`web/build.sh` legt die fertige Seite in `web/crates/rzapp/dist/`. Zum Ausprobieren genügt ein
beliebiger statischer Webserver:

```bash
python3 -m http.server -d web/crates/rzapp/dist
```

## Veröffentlichen

`.github/workflows/pages.yml` baut bei jedem Push auf `main` und veröffentlicht
`web/crates/rzapp/dist/` über GitHub Pages. Der Build setzt `PUBLIC_URL` auf den Repo-Pfad
(`/ronzheimer-gaestekarte/`), damit die Assets unter der Projektseite gefunden werden.

## Daten und Deutung

Die Einordnung ist keine Vermessung, sondern eine mit Quellen belegte Einschätzung. `0` heißt
Mitte, `NONE` heißt „nicht belegbar“ — fehlende Werte werden nie als 0 gelesen. Nur 24 der 307
Gäste haben alle drei Achsen und stehen deshalb im 3D-Raum.

## Lizenzen

Eigener Code: MIT OR Apache-2.0. SurrealDB steht unter der Business Source License 1.1; Plotly
unter der MIT-Lizenz. Die zitierten Inhalte und Quellen gehören ihren jeweiligen Urhebern.
