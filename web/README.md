# Die Ronzheimer-Gästekarte

Eine statische, clientseitige Web-App über die Gäste des Podcasts von Paul Ronzheimer und Filipp
Piatov: 307 Personen, eingeordnet auf drei Achsen (links–rechts, liberal–autoritär,
kollektivistisch–individualistisch), als drehbare 3D-Punktwolke — plus ein SurrealQL-Notizbuch, das
die Datenbank direkt im Browser befragt.

Kein Server, keine Abfragen nach außen: [SurrealDB 3.3](https://surrealdb.com) läuft als
WebAssembly in einem Web-Worker, lädt den Korpus beim Seitenaufruf in den Arbeitsspeicher und wird
danach schreibgeschützt versiegelt.

## Aufbau

```
web/
├── Cargo.toml                  Workspace (Rust 1.98.0, pinned in rust-toolchain.toml)
├── export.py                   Datensatz aus der laufenden SurrealDB ausstellen
├── build.sh                    Datensatz + trunk build --release
└── crates/
    ├── rzcore/                 Protokoll (Manifest, Request/Reply) + Engine + Beispielabfragen
    │   ├── engine.rs           Korpus in SurrealDB (Mem), laden, versiegeln, abfragen
    │   ├── web.rs              fetch als Text (App und Worker)
    │   └── gallery.rs          Beispielabfragen (geteilt mit rzcheck)
    ├── rzworker/               Web-Worker: lädt den Korpus, beantwortet Abfragen
    ├── rzapp/                  Leptos-Oberfläche (csr)
    │   ├── src/viewer.rs       3D-Punktwolke + Filter
    │   ├── src/notebook.rs     SurrealQL-Notizbuch
    │   ├── src/dossier.rs      Personendossier
    │   ├── plot3d.js           Plotly-Brücke (Rendern, Klick → Rust)
    │   └── public/data/        ausgestellter Datensatz (export.py)
    └── rzcheck/                nativer Check: laden, versiegeln, alle Beispielabfragen
```

Vorbilder: das Omdurman-Archiv (`rgcore`/`rgworker`/`rgapp`/`rgcheck`) und der
bavovniatko-Knowledge-Base-Explorer.

## Entwickeln

```bash
# 1. Datenbank starten (nur zum Export nötig)
docker start ronzheimer-surrealdb

# 2. Datensatz ausstellen
python3 web/export.py

# 3. Prüfen, dass der Datensatz im Browser wie nativ funktioniert
cd web
cargo run -p rzcheck --release

# 4. Lokal ausliefern
(cd crates/rzapp && trunk serve)      # http://127.0.0.1:8772
```

`trunk serve` baut App und Worker; der Worker wird als klassisches Script geladen
(`rzworker_loader.js`), weil `wasm-bindgen` im Worker ohne Bundler arbeiten muss.

### Datensatz aktualisieren

`export.py` liest die Tabellen über die HTTP-Schnittstelle aus (`../sdb.py`,
`../.surreal-credentials`) und schreibt SurrealQL-Dateien nach `crates/rzapp/public/data/`:

| Datei | Inhalt |
| --- | --- |
| `schema.surql` | Schema aus `../schema.surql`, Gäste dürfen nur `SELECT` |
| `data/person.surql` | 307 Personen |
| `data/episode.surql` | 714 Folgen |
| `data/appeared_in.surql` | 588 Auftritte (Relation) |
| `data/assessment.surql` | 307 Bewertungen (Runde `web_r1`) |
| `manifest.json` | Ladereihenfolge, Größen, Inhalts-Hash |

Der Hash landet im Dateinamen des Workers (`?v=…`), damit ein Deploy nie alte gecachte Dateien mit
neuen mischt. `python3 export.py --check` prüft, ob der ausgestellte Stand noch zur Datenbank passt.

## Veröffentlichen

```bash
python3 web/export.py
web/build.sh                  # -> web/crates/rzapp/dist/
```

`dist/` ist reines Static Hosting (GitHub Pages, Netlify, ein beliebiger Webserver). Die Seite
braucht `Cross-Origin-Opener-Policy`/`Cross-Origin-Embedder-Policy` **nicht**, weil SurrealDB hier
ohne Threads und ohne SharedArrayBuffer läuft.

Für eine Projektseite unter `/<repo>/` den Pfad beim Bauen mitgeben:

```bash
PUBLIC_URL=/ronzheimer-gaestekarte/ web/build.sh
```

`.github/workflows/pages.yml` erledigt das automatisch und veröffentlicht bei jedem Push auf
`main`.

## Daten und Deutung

Die Einordnung ist keine Vermessung, sondern eine mit Quellen belegte Einschätzung. `0` heißt
Mitte, `NONE` heißt „nicht belegbar“ — fehlende Werte werden nie als 0 gelesen. Nur 24 der 307
Gäste haben alle drei Achsen und stehen deshalb im 3D-Raum; alle anderen sind über Suche, Filter
und die Liste unter dem Diagramm erreichbar. Außen- und Sicherheitspolitik ist keine eigene Achse:
Sie ist ein Faktor, der in die drei Achsen einfließt, wo er für sie aussagekräftig ist. In Runde 1
blieb sie weitgehend außen vor.

## Lizenzen

Eigener Code: MIT OR Apache-2.0. SurrealDB steht unter der Business Source License 1.1; Plotly unter
der MIT-Lizenz (`crates/rzapp/public/vendor/plotly-2.35.2.min.js`).
