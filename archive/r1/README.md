# Archiv: Runde 0/1 (Dezember 2026)

Einmalige Extraktions- und Zwischenstände aus der ersten Recherche-Runde. Sie werden für den
aktuellen Korpus nicht mehr gebraucht und sind nur zur Nachvollziehbarkeit aufbewahrt.

| Datei | Zweck |
|---|---|
| `build.py` | Gast-Erkennung aus dem RSS-Feed → `ronzheimer_folgen_2025_2026.md`. **Wird noch von `../../import_r1.py` als Text eingelesen** (Regeln der Gast-Erkennung). |
| `parse.py`, `parse2.py`, `roles.py` | Erste Parser-Versuche für Gästenamen und Rollen |
| `g.txt`, `nog.txt`, `out.txt`, `lists.txt`, `roles.txt` | Zwischenausgaben dieser Parser |
| `merge.py` | Führt `research/batch_XX.jsonl` (Runde 1) zu den beiden `ronzheimer_gaeste_einordnung_recherchiert.*` zusammen |
| `ronzheimer_gaeste_einordnung*.md/.json` | Ergebnis von Runde 1 (ganzzahlige Achsen, 24 vollständig eingeordnete Gäste) – überholt durch Runde 3 in SurrealDB |

Die Skripte erwarten, aus diesem Ordner heraus gestartet zu werden (`build.py`, `roles.py` nutzen relative Pfade).
