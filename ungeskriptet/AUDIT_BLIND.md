# Blind-Audit der Gästebewertungen: `{ungeskriptet}` (Ben Berndt, 2025/2026)

**Datum:** 9. Dezember 2026  
**Umfang:** Alle **86** neu recherchierten, bewerteten Gäste von `{ungeskriptet}` (9 parallele Blind-Agenten à 9–10 Gäste; die 8 weiteren bewerteten Gäste mit Überschneidung zu *RONZHEIMER.* wurden bereits im Ronzheimer-Blind-Audit geprüft und konsistent übernommen).  
**Methode:** Jeder Blind-Agent erhielt ausschließlich `name`, den Kontextsatz aus dem RSS-Feed (`feeds.megaphone.fm/UNGESKRIPTETMEDIAGMBH9200557996`) und die abstrakte `−2.0 … +2.0`-Skala — ohne Einsicht in bestehende Werte, Belege oder Quellen — und recherchierte unabhängig per Websuche.

## 1. Gesamtübereinstimmung (Inter-Rater-Reliabilität)

| Achse | Gemeinsam bewertet (`n`) | MAE (`\|Δ\|`) | Korrelation (`r`) | Systematischer Bias (`Blind − Initial`) | Max. `\|Δ\|` |
| --- | ---: | ---: | ---: | ---: | ---: |
| `lr` (Links–Rechts) | 59 | **0.12** | **0.986** | −0.04 | 0.50 |
| `ki` (Kollektiv–Individualistisch) | 46 | **0.13** | **0.983** | +0.04 | 0.80 |
| `la` (Liberal–Autoritär) | 56 | **0.17** | **0.969** | −0.02 | 0.60 |

Sehr hohe unabhängige Übereinstimmung (`r = 0.969–0.986`) ohne systematische Schlagseite (`Bias ≈ 0.00`).

## 2. Entdeckte Abweichungen & Abgleich (6 Fälle mit `\|Δ\| ≥ 0.5` oder Vorzeichenwechsel)

| Gast | Achse | Initial | Blind | **Neu** | Begründung des Abgleichs |
| --- | :---: | ---: | ---: | ---: | --- |
| **Björn Höcke** | `ki` | −0.4 | +0.4 | **0.0** | Verbindet sozialchauvinistisch-protektionistische Rhetorik („solidarischer Patriotismus“) mit AfD-Steuersenkungen und restriktiver „Bürgerarbeit“ → gemischt-populistische Mitte (`0.0`). |
| **Joana Cotar** | `la` | +0.2 | +0.8 | **+0.5** | Starkes digital-bürgerrechtliches Engagement (gegen Chatkontrolle, *Free Speech Aid*) steht neben langjährig restriktiver Migrationspolitik aus ihrer AfD-Bundestagszeit → moderat `+0.5`. |
| **Vince Ebert** | `la` / Konf. | +0.6 (`hoch`) | 0.0 (`mittel`) | **+0.3 (`mittel`)** | Parteiloser Physiker/Kabarettist mit klar marktliberalem Profil (`ki +1.4`), aber ohne autoritäre Ordnungsagenda; Konfidenz auf `mittel` kalibriert. |
| **Christoph Heuermann** | `la` | −0.8 | −1.4 | **−1.2** | Expliziter Anarchokapitalist (*Staatenlos*) mit strikter Ablehnung staatlicher Überwachung, Lockdowns und Zwangssysteme; Anti-Woke-Kritik dämpft nur leicht → `−1.2`. |
| **Jörg Sprave** | `lr` | +1.1 | +0.6 | **+0.8** | Parteiloser Ein-Themen-Lobbyist für liberales Waffenrecht und gegen Regulierung; `+0.8` (`niedrig`) vermeidet Gleichsetzung mit Unions-/FDP-Spitzenpolitik. |
| **Marcin Zabinski** | `lr` / `la` | +0.7 / +0.7 | +1.2 / +1.0 | **+0.9 / +0.8** | Libertär-konservative System-, Steuer- und Migrationskritik (*Freiformation*), ohne Parteibindung (`niedrig`). |
