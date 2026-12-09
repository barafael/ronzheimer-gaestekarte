# Podcast-Gästekarte (Ronzheimer & {ungeskriptet})

Politische Einordnung der Gäste von **RONZHEIMER.** (Paul Ronzheimer & Filipp Piatov, 307 Gäste, 714 Folgen)
und **{ungeskriptet}** (Ben Berndt, 198 Gäste, 249 Folgen) im Zeitraum 2025/2026 auf drei kontinuierlichen
Achsen (`−2.0 … +2.0`): **links–rechts**, **liberal–autoritär** und **kollektivistisch–individualistisch** —
mit 2D-Projektionen, 3D-Raum, Personendossiers (inkl. belegter Einzelpositionen/Stances) und einem
SurrealQL-Notizbuch direkt im Browser.

**Website:** <https://barafael.github.io/ronzheimer-gaestekarte/>

Die Seite ist reines Static Hosting: Karte und Dossiers laden sofort aus kompakten JSON-Bundles
(`viewer.json`, `ungeskriptet.json`); für das SurrealQL-Notizbuch startet SurrealDB 3.3 bei Bedarf als
WebAssembly in einem Web-Worker und wird schreibgeschützt versiegelt. Abfragen verlassen den Browser nicht.

## Inhalt

- `web/` — Leptos-Frontend, Worker, Datensatz-Export und nativer Check ([`web/README.md`](web/README.md))
- `schema.surql` — SurrealDB-Schema (`option<float>`-Achsen, `podcast`-Feld auf `episode`, `SELECT`-Rechte für Gäste)
- `research/` — Ronzheimer-Recherche (Runden 1–3), Validierer (`check_round.py r2|r3`) und Blind-Audit (`AUDIT_R3_BLIND.md`)
- `ungeskriptet/` — `{ungeskriptet}`-RSS-Feed, Gäste-Extraktion, Recherche (`guests_all.jsonl`) und Blind-Audit (`AUDIT_BLIND.md`)
- `sdb.py`, `import_r1.py`, `import_round.py r2|r3`, `import_ungeskriptet.py` — SurrealDB-Client und Importer
- `archive/r1/` — frühe Runde-0/1-Skripte und Zwischenausgaben (siehe dortiges README)

## Lokal entwickeln & bauen

```bash
# 1. Datenbank starten (nur zum Importieren/Exportieren nötig)
docker start ronzheimer-surrealdb
python3 -I research/check_round.py r3
python3 -I import_round.py r3          # vollständiger Neuaufbau: import_r1.py, import_round.py r2, … r3
python3 -I import_ungeskriptet.py
python3 web/export.py

# 2. Nativer Check: laden, versiegeln, alle Beispielabfragen, Schreibschutz
(cd web && cargo run -p rzcheck --release)

# 3. Lokal mit Trunk ausliefern (http://127.0.0.1:8772)
(cd web/crates/rzapp && trunk serve --release)

# 4. Produktions-Build nach web/crates/rzapp/dist/
./web/build.sh
```

## Veröffentlichen

`.github/workflows/pages.yml` baut bei jedem Push auf `main` mit Trunk (`PUBLIC_URL=/<repo>/`) und
veröffentlicht `web/crates/rzapp/dist/` über GitHub Pages.

## Daten und Methodik

- Quellen sind kanonische URLs. Die Recherche-Agenten lieferten zunächst Google-Grounding-Weiterleitungen
  (`vertexaisearch.cloud.google.com/grounding-api-redirect/…`); sie wurden einmalig per HTTP auf ihr Ziel
  aufgelöst. Die wenigen, die schon abgelaufen waren (HTTP 404) und der einzige Beleg sind, bleiben stehen und
  werden im Dossier als „Quelle abgelaufen“ angezeigt.
- Alle Achsen laufen von `−2.0` bis `+2.0` (1 Nachkommastelle); `0.0` heißt Mitte, `NONE` heißt „nicht belegbar“.
- Alle eingeordneten Gäste beider Podcasts wurden durch unabhängige Blind-Agenten gegengeprüft
  (`r = 0,95–0,99`, kaum Bias; Abweichungen dokumentiert in `research/AUDIT_R3_BLIND.md` und `ungeskriptet/AUDIT_BLIND.md`).

## Lizenzen

Eigener Code: MIT OR Apache-2.0. SurrealDB steht unter der Business Source License 1.1; Plotly (`gl3d`)
unter der MIT-Lizenz. Die zitierten Inhalte und Quellen gehören ihren jeweiligen Urhebern.
