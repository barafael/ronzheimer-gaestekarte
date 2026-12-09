# Blind-Audit der Gästebewertungen: `{ungeskriptet}` (Ben Berndt, 2025/2026)

**Datum:** 9. Dezember 2026  
**Umfang:** Alle **86** neu eingeordneten Gäste aus `{ungeskriptet}` (9 parallele Blind-Agenten à 9–10 Gäste; die 8 bereits im Ronzheimer-R3-Korpus enthaltenen Überschneidungsgäste waren bereits blind-auditiert).  
**Methode:** Strikte Blind-Evaluation ohne Zugriff auf bestehende Werte, Belege oder Quellen (nur `name`, Folgen-Kontextsatz und abstrakte `−2.0 … +2.0`-Skala), anschließend programmatischer Diff und manueller Abgleich.

## 1. Gesamtübereinstimmung (Inter-Rater-Reliabilität)

| Achse | Gemeinsam bewertet (`n`) | MAE (`\|Δ\|`) | Korrelation (`r`) | Bias (`Blind − Initial`) | Max. `\|Δ\|` |
| --- | ---: | ---: | ---: | ---: | ---: |
| `lr` (Links–Rechts) | 61 | **0.11** | **0.986** | −0.05 | 0.50 |
| `ki` (Kollektiv–Individualistisch) | 48 | **0.13** | **0.986** | −0.03 | 0.60 |
| `la` (Liberal–Autoritär) | 56 | **0.20** | **0.962** | −0.11 | 0.90 |

## 2. Entdeckte Abweichungen & Abgleich (12 Anpassungen)

### A. Numerische Kalibrierungen (4 Gäste)

| Gast | Achse | Initial | Blind | **Neu** | Begründung |
| --- | :---: | ---: | ---: | ---: | --- |
| **Horst Lüning** | `la` | +0.7 | −0.2 | **+0.2** | Verbindet libertäre Staats-/Corona-Kritik mit konservativer Migrationskritik → leicht ordnungsorientierte Mitte. |
| **Joachim Steinhöfel** | `la` | −0.8 | 0.0 | **−0.4** | Starke Meinungsfreiheits- und NetzDG-/Zensurkritik neben rechtskonservativer Migrations- und Kulturkritik. |
| **Ulrich Siegmund** | `ki` | +0.9 | +0.3 | **+0.6** | Verbindet AfD-Deregulierungskurs mit sozialpopulistischen Forderungen. |
| **Christian Dürr** | `la` | +0.3 | −0.2 | **0.0** | Klassischer FDP-Bürgerrechtsliberalismus im Gleichgewicht mit strengerer Migrationssteuerung. |

### B. Rückstufungen auf `n.e.` (8 Gäste — vom Blind-Audit als Über-Einordnung erkannt)

| Gast | Initial (`niedrig`) | **Neu** | Begründung |
| --- | --- | :---: | --- |
| **Paul Ronzheimer** | `lr +0.5, la +0.5` | **`n.e.`** | Parteiloser Journalist/Kriegsreporter; keine Einordnung aus Arbeitgeber/Medium. |
| **Christoph Juhn** | `ki +0.9` | **`n.e.`** | Steuerberater/Professor im Rahmen fachlicher Steuergestaltung ohne politische Agenda. |
| **Kaya Yanar** | `la −0.6` | **`n.e.`** | Komiker/Unterhalter ohne politische Programmatik. |
| **Martin Wehrle** | `ki −0.7` | **`n.e.`** | Karriereberater/Coach mit breiter Alltagskritik ohne konsistente politische Verortung. |
| **Salim Samatou** | `lr +0.6, ki +0.9` | **`n.e.`** | Stand-up-Comedian/Podcaster ohne parteipolitische Festlegung. |
| **Wolfram Jarosch** | `la −0.8` | **`n.e.`** | Betroffener Angehöriger (Vater von Maja T.), kein politischer Akteur. |
| **Fabio Perlungo** | `la −0.6` | **`n.e.`** | Rapper mit punktuellen Corona-Provokationen, distanzierte sich von politischen Lagern. |
| **Alexander Teske** | `lr +0.6` | **`n.e.`** | ÖRR-Medienkritik als Ex-Redakteur begründet keine parteipolitische `lr`-Einordnung. |
