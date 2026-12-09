# Podcast-Gästekarte — Web-App (`web/`)

Statische, clientseitige Leptos-App für **RONZHEIMER.** (`#/`, 307 Gäste) und **{ungeskriptet}**
(`#/ungeskriptet`, 198 Gäste) mit 2D-Projektionen, 3D-Punktwolke (Plotly `gl3d`), Personendossiers inkl.
belegter Stances sowie einem SurrealQL-Notizbuch auf Basis von [SurrealDB 3.3](https://surrealdb.com) (WASM).

## Aufbau

```
web/
├── Cargo.toml                  Workspace (opt-level="s", lto="thin", strip="debuginfo")
├── export.py                   Exportiert SurrealQL + viewer.json + ungeskriptet.json
├── build.sh                    trunk build --release -> crates/rzapp/dist/
└── crates/
    ├── rzcore/                 Protokoll, In-Memory-SurrealDB-Engine, Beispielabfragen
    ├── rzworker/               Web-Worker (startet bei Bedarf im Notizbuch)
    ├── rzapp/                  Leptos-Frontend (CSR)
    │   ├── src/viewer.rs       2D/3D-Ansicht, Filterleiste, Gästeliste & Dossier
    │   ├── src/dossier.rs      Achsen-Tracks, Belege, Stances & kanonische Quellen
    │   ├── src/notebook.rs     SurrealQL-Notizbuch über beide Podcasts
    │   ├── plot3d.js           Plotly-gl3d-Brücke (2D-Kompass + 3D-Raum)
    │   └── public/data/        Ausgestellter Korpus (viewer.json, ungeskriptet.json, *.surql)
    └── rzcheck/                Nativer Check: laden, versiegeln, Galerie-Abfragen, Schreibschutz
```

## Entwickeln

```bash
# Datensatz aus laufender SurrealDB aktualisieren
docker start ronzheimer-surrealdb
python3 web/export.py

# Nativer Check (lädt denselben Korpus wie der Browser-Worker)
cd web && cargo run -p rzcheck --release

# Lokal mit Trunk servieren (http://127.0.0.1:8772)
(cd crates/rzapp && trunk serve --release)
```

## Veröffentlichen

```bash
./web/build.sh
# oder für eine GitHub-Pages-Projektseite:
PUBLIC_URL=/ronzheimer-gaestekarte/ ./web/build.sh
```

`.github/workflows/pages.yml` baut und veröffentlicht automatisch bei jedem Push auf `main`.
