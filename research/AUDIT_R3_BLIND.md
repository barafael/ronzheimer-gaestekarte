# Blind-Audit der Gästebewertungen (Runde 3 / `web_r3`)

**Datum:** 8. Dezember 2026  
**Umfang:** Alle **133** in `research/r3/` eingeordneten Gäste (14 parallele Blind-Agenten à 9–10 Gäste).  
**Methode:** Jeder Agent erhielt ausschließlich `name`, den kurzen Kontextsatz aus dem RSS-Feed (`batch_XX_input.txt`) und die abstrakte `−2.0 … +2.0`-Skala — ohne Einsicht in bestehende Werte, Belege, Quellen oder namentliche Anker — und recherchierte unabhängig per Websuche. Anschließend wurden alle Abweichungen programmatisch erfasst und manuell anhand der Primärbelege abgeglichen.

## 1. Gesamtübereinstimmung (Inter-Rater-Reliabilität)

| Achse | Gemeinsam bewertet (`n`) | MAE (`\|Δ\|`) | Korrelation (`r`) | Systematischer Bias (`Blind − R3`) | Max. `\|Δ\|` |
| --- | ---: | ---: | ---: | ---: | ---: |
| `lr` (Links–Rechts) | 89 | **0.11** | **0.987** | −0.02 | 0.70 |
| `ki` (Kollektiv–Individualistisch) | 70 | **0.20** | **0.963** | +0.01 | 1.20 |
| `la` (Liberal–Autoritär) | 70 | **0.18** | **0.954** | −0.02 | 0.90 |

Die unabhängige Blind-Bewertung bestätigt das Gesamtsystem ohne systematische Schlagseite (`Bias ≈ 0.00`, `r > 0.95` auf allen drei Achsen).

## 2. Entdeckte Abweichungen & Abgleich (Reconciliation)

Alle 12 numerischen Ausreißer (`\|Δ\| ≥ 0.5` oder Vorzeichenwechsel) sowie alle 3 Fälle, in denen der Blind-Agent `n.e.` vergab, wurden einzeln geprüft:

### A. Übernommene / kalibrierte Anpassungen (11 Gäste)

| Gast | Batch | Achse | R3 alt | Blind | **Neu** | Begründung des Abgleichs |
| --- | :---: | :---: | ---: | ---: | ---: | --- |
| **Moritz Schularick** | 04 | `ki` | +0.8 | −0.4 | **+0.2** | R3 gewichtete Sozial-/Rentenreformen zu stark und unterschätzte sein Gewicht als Schuldenbremsen-Kritiker und Impulsgeber des 500-Mrd.-€-Investitionspakets; beide Impulse ergeben ein pragmatisch-gemischtes Zentrum. |
| **Anne-Marie Großmann** | 07 | `ki` | +1.1 | +0.1 | **+0.7** | Bürokratieabbau & CDU-Wirtschaftsrat einerseits, aber ausdrückliche Forderung nach subventioniertem Industriestrompreis andererseits → moderat +0.7. |
| **Tim Röhn** | 06 | `la` | −0.7 | +0.2 | **`null` (n.e.)** | Gegenläufige journalistische Kommentare (Corona-Grundrechtskritik vs. ordnungsorientierte Migrationskritik) bei primärer Reporterrolle erlauben keine konsistente Achsenverortung. |
| **Mirko Drotschmann** | 08 | `lr` | −0.4 | `null` | **`null` (n.e.)** | Einjähriges SPD-Kommunalmandat während des Studiums (2009–2010) liegt über 15 Jahre zurück und trägt gegenüber neutraler journalistischer Rolle (ZDF/funk) keine aktuelle Einordnung. |
| **René Pfister** | 07 | `la` | −0.6 | +0.3 | **−0.2** | Verbindet liberale Meinungsfreiheits- und Anti-MAGA-Positionen mit konservativer Kritik an Identitätspolitik/Migration → nahe der liberalen Mitte. |
| **Mathias Döpfner** | 04 | `la` | +0.8 | 0.0 | **+0.4** | Anti-Woke- und Migrationskritik stehen neben einem stark libertären Freiheits- und Meinungsfreiheitsverständnis → moderat +0.4 statt nahe Spahn (+1.0). |
| **Düzen Tekkal** | 01 | `lr` | 0.0 | +0.7 | **+0.3** | Zwei CDU-Schattenkabinette (2016/2017) ziehen leicht ins Mitte-Rechts-Spektrum; Blind-Behauptung „CDU-Mitglied“ bleibt unbelegt, Grünen-Nominierung Nov. 2026 bestätigt. |
| **Tugay Saraç** | 09 | `la` | −1.1 | −0.5 | **−0.8** | Klar gesellschaftsliberal (LGBTIQ*/Pluralismus), aber schmale Themenfokussierung und Kritik auch an linker Tabuisierung. |
| **Dominik Geppert** | 08 | `ki` | +0.9 | `null` | **+0.6** | Marktorientierte Publizistik (2003/2013) real belegt, aber älter und neben primär akademischer Rolle → abgeschwächt auf +0.6 (`niedrig`). |
| **Werner Plumpe** | 08 | `ki` | +0.8 | +1.3 | **+1.0** | Durchgehend kapitalismusfreundliche, lenkungskritische Publizistik (*Das kalte Herz*) rechtfertigt klares +1.0 (`niedrig` wegen schmaler Quellenbasis). |
| **Roderich Kiesewetter** | 03 | `la` | −0.1 | +0.6 | **+0.1** | Blind übersah liberales Migrations-Abstimmungsverhalten (UN-Migrationspakt, Nichtteilnahme Zustrombegrenzungsgesetz Jan. 2025); Sicherheits-/Dienstpflicht-Akzent hebt ihn leicht von −0.1 auf +0.1. |

### B. Beibehaltene R3-Bewertungen (4 Gäste — R3 hatte stärkere Primärbelege)

| Gast | Batch | Achse | R3 (beibehalten) | Blind | Warum R3 beibehalten wurde |
| --- | :---: | :---: | ---: | ---: | --- |
| **Michael Wolffsohn** | 10 | `la` | **+1.2** | +0.6 | R3 belegt Primärzitate (Folter-Aussage 2004 bei Maischberger, wiederholte Wehr-/Dienstpflicht-Forderungen 2014–2016), die dem Blind-Agenten fehlten. |
| **Jan „Monchi“ Gorkow** | 09 | `lr` | **−0.9** (`niedrig`) | −1.5 (`hoch`) | Blind übersah das aktuelle Buch *Jenseits der Brandmauer* (08/2026) mit ausdrücklicher Distanzierung von der linken Szene. |
| **Alexander Graf Lambsdorff** | 09 | `la` | **−0.9** | −0.4 | R3 stützt sich auf konkret dokumentierte Bürgerrechtspositionen (scharfe Ablehnung Vorratsdatenspeicherung, Einwanderungsgesetz, LSBTIQ*-Rechte). |
| **Thilo Mischke** | 05 | `lr` | **−0.7** (`niedrig`) | `null` | R3 belegt die eigene SPD-Mitgliedschaft über ein Primärinterview (*Tagesspiegel*, 25.01.2021), das der Blind-Agent nicht fand. |
