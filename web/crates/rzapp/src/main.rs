//! Die Ronzheimer-Gästekarte. Eine statische, clientseitige Seite: der Korpus läuft als SurrealDB
//! (WebAssembly) in einem Web-Worker (crates/rzworker); diese Krate ist die Leptos-Oberfläche.
//! Aufgebaut nach dem Omdurman-Archiv und dem bavovniatko-Knowledge-Base-Explorer.

mod data;
mod dossier;
mod kb;
mod notebook;
mod person;
mod router;
mod ui;
mod viewer;

use leptos::prelude::*;
use wasm_bindgen::prelude::*;

use data::ViewerBundle;
use kb::{BUILD, Kb, Status};
use notebook::Notebook as NotebookPage;
use person::PersonPage;
use router::{Route, Router, href};
use viewer::Viewer as CloudPage;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Podcast {
    Ronzheimer,
    Ungeskriptet,
}

/// Die aktuell angeklickte Person; `plot3d.js` setzt sie über `window.rzOnSelect`.
#[derive(Clone, Copy)]
pub struct Selection(pub RwSignal<Option<String>>);

/// Sofort geladener Datensatz für Ronzheimer (`data/viewer.json`).
#[derive(Clone, Copy)]
pub struct ViewerData(pub LocalResource<Result<ViewerBundle, String>>);

/// Sofort geladener Datensatz für {ungeskriptet} (`data/ungeskriptet.json`).
#[derive(Clone, Copy)]
pub struct UngeskriptetData(pub LocalResource<Result<ViewerBundle, String>>);

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(App);
}

fn install_select_callback(selected: RwSignal<Option<String>>) {
    let cb = Closure::<dyn FnMut(String)>::new(move |id: String| selected.set(Some(id)));
    if let Some(w) = web_sys::window() {
        let _ = js_sys::Reflect::set(&w, &JsValue::from_str("rzOnSelect"), cb.as_ref());
    }
    cb.forget();
}

#[component]
fn App() -> impl IntoView {
    let kb = Kb::new();
    provide_context(kb);
    let viewer_data = LocalResource::new(|| async { data::fetch_viewer_bundle(BUILD).await });
    provide_context(ViewerData(viewer_data));
    let ungeskriptet_data =
        LocalResource::new(|| async { data::fetch_ungeskriptet_bundle(BUILD).await });
    provide_context(UngeskriptetData(ungeskriptet_data));
    let Router(route) = Router::start();
    provide_context(Router(route));
    let selected = RwSignal::new(None::<String>);
    provide_context(Selection(selected));
    install_select_callback(selected);
    Effect::new(move |_| {
        let _ = route.get();
        selected.set(None);
    });

    view! {
        <header class="site-header">
            <a class="brand" href="#/">
                <span class="title">"Podcast-Gästekarte"</span>
                <span class="subtitle">"Drei Achsen · Ronzheimer & {ungeskriptet}"</span>
            </a>
            <nav>
                <a class="tab" class:active=move || matches!(route.get(), Route::Home | Route::Person(_)) href="#/">
                    "Ronzheimer"
                </a>
                <a class="tab" class:active=move || matches!(route.get(), Route::Ungeskriptet | Route::UngeskriptetPerson(_)) href="#/ungeskriptet">
                    "{ungeskriptet}"
                </a>
                <a class="tab" class:active=move || matches!(route.get(), Route::Notebook(_)) href="#/notebook">
                    "Notizbuch"
                </a>
                <a class="tab" class:active=move || matches!(route.get(), Route::About) href="#/about">
                    "Über die Karte"
                </a>
            </nav>
            <div class="header-side"><LoadStatus /></div>
        </header>
        <main>
            {move || match route.get() {
                Route::Home => view! { <div class="podcast-ronzheimer"><CloudPage podcast=Podcast::Ronzheimer /></div> }.into_any(),
                Route::Person(key) => view! { <PersonPage slug=key podcast=Podcast::Ronzheimer /> }.into_any(),
                Route::Ungeskriptet => view! { <article class="podcast-ungeskriptet"><CloudPage podcast=Podcast::Ungeskriptet /></article> }.into_any(),
                Route::UngeskriptetPerson(key) => view! { <PersonPage slug=key podcast=Podcast::Ungeskriptet /> }.into_any(),
                Route::Notebook(q) => view! { <NotebookPage initial=q /> }.into_any(),
                Route::About => view! { <About /> }.into_any(),
            }}
        </main>
        <footer class="site-footer">
            <div>
                {move || {
                    let t = viewer_data
                        .get()
                        .and_then(Result::ok)
                        .map(|b| b.tables)
                        .unwrap_or_else(|| kb.tables.get());
                    let n = |k: &str| t.get(k).copied().unwrap_or(0);
                    view! {
                        <span>{format!(
                            "{} Gäste · {} Folgen · {} Auftritte · {} Bewertungen · {} Positionen",
                            n("person"), n("episode"), n("appeared_in"), n("assessment"), n("stance")
                        )}</span>
                    }
                }}
                " · Datenstand 7. Dezember 2026 · "
                <a href=href(&Route::About)>"Methode und Grenzen"</a>
            </div>
            <div class="fine">
                "SurrealDB 3.3 läuft als WebAssembly im Browser ("
                <a href="https://github.com/surrealdb/surrealdb/blob/main/LICENSE" target="_blank" rel="noopener noreferrer">"Business Source License 1.1"</a>
                ") · Abfragen verlassen deinen Rechner nicht."
            </div>
        </footer>
    }
}

#[component]
fn LoadStatus() -> impl IntoView {
    let kb = expect_context::<Kb>();
    let vd = expect_context::<ViewerData>();
    move || match kb.status.get() {
        Status::Idle => match vd.0.get() {
            Some(Ok(b)) => view! {
                <div class="status ready">{format!("{} Gäste · bereit", b.people.len())}</div>
            }
            .into_any(),
            Some(Err(e)) => {
                view! { <div class="status failed">{format!("Laden fehlgeschlagen: {e}")}</div> }
                    .into_any()
            }
            None => view! { <div class="status loading">"Gästekarte lädt …"</div> }.into_any(),
        },
        Status::Loading(p) if p.file == "wasm" => view! {
            <div class="status loading" title="SurrealDB WebAssembly-Engine wird geladen">
                <span>"SurrealDB-Engine lädt …"</span>
                <progress></progress>
            </div>
        }
        .into_any(),
        Status::Loading(p) => {
            let pct = (p.done_bytes as f64 / p.total_bytes.max(1) as f64 * 100.0).round();
            view! {
                <div class="status loading" title=p.file.clone()>
                    <span>{format!("Notizbuch-DB lädt … {pct}%")}</span>
                    <progress max="100" value=pct.to_string()></progress>
                </div>
            }
            .into_any()
        }
        Status::Ready { tables, ms, .. } => {
            let rows: u64 = tables.values().sum();
            view! {
                <div class="status ready">{format!("{rows} Datensätze · {:.1} s", ms / 1000.0)}</div>
            }
            .into_any()
        }
        Status::Failed(e) => {
            view! { <div class="status failed">{format!("Laden fehlgeschlagen: {e}")}</div> }
                .into_any()
        }
    }
}

#[component]
fn About() -> impl IntoView {
    let kb = expect_context::<Kb>();
    let vd = expect_context::<ViewerData>();
    view! {
        <article class="about prose">
            <div class="page-head">
                <h1>"Über diese Karte"</h1>
                <p class="lede">
                    "Die Gäste des Podcasts von Paul Ronzheimer und Filipp Piatov, eingeordnet auf drei Achsen — "
                    "und als Datenbank, die man selbst befragen kann."
                </p>
            </div>

            <h2>"Was hier steht"</h2>
            <p>
                "Grundlage sind 714 Folgen aus dem offiziellen RSS-Feed (2025 und 2026) und 307 Personen, die darin "
                "als Gäste auftreten, mit 588 Auftritten. Für jede Person wurde im Web recherchiert, wie sie "
                "politisch einzuordnen ist. Das Ergebnis steht in der SurrealDB-Datenbank "
                <code>"db/ronzheimer.db"</code>" und wird auf dieser Seite in den Browser geladen."
            </p>

            <h2>"Die drei Achsen"</h2>
            <p>"Jede Achse läuft kontinuierlich von −2,0 bis +2,0 (auf eine Nachkommastelle kalibriert). 0,0 ist die Mitte; "<code>"NONE"</code>" heißt, dass sich die Position nicht belegen ließ."</p>
            <ul class="axis-help wide">
                <li><b>"Links ↔ Rechts"</b>" — wirtschafts- und gesellschaftspolitische Gesamtposition, −2 links, +2 rechts."</li>
                <li><b>"Liberal ↔ Autoritär"</b>" — −2 liberal, +2 autoritär bzw. ordnungsorientiert."</li>
                <li><b>"Kollektivistisch ↔ Individualistisch"</b>" — −2 kollektivistisch, +2 individualistisch, vor allem Wirtschaft und Soziales."</li>
            </ul>
            <p class="small muted">
                "Außen- und Sicherheitspolitik ist keine eigene Achse. Sie ist ein Faktor, der in die drei Achsen "
                "einfließt, wo er für die Einordnung aussagekräftig ist: Wer etwa Bündnisse und Völkerrecht "
                "grundsätzlich infrage stellt, kann auf der liberal–autoritären Achse anders liegen als jemand, "
                "der Menschenrechte und multilaterale Institutionen betont."
            </p>
            <p>
                "Die drei Achsen sind empirisch gekoppelt. Bei den 24 vollständig eingeordneten Gästen korrelieren "
                "links–rechts und liberal–autoritär mit r = 0,82, links–rechts und kollektivistisch–individualistisch "
                "mit r = 0,71, die beiden übrigen mit r = 0,65. Die erste Hauptkomponente erklärt 82 % der Varianz und "
                "liegt fast genau auf der Diagonalen. Die sichtbare Diagonale in der Punktwolke ist deshalb kein "
                "Darstellungsfehler: Rechte Einordnungen gehen in dieser Runde häufig mit autoritären und "
                "individualistischen Einordnungen einher — und umgekehrt. Wer die Achsen unabhängig auswerten will, "
                "kann das im Notizbuch tun."
            </p>

            <h2>"Wie die Einordnung entsteht"</h2>
            <p>
                "Zu jeder Person sammelt die Recherche öffentliche Quellen und formuliert eine Begründung. "
                "Der Status sagt, wie weit das gediehen ist: "
                <span class="badge status-eingeordnet">"eingeordnet"</span>", "
                <span class="badge status-teilweise">"teilweise"</span>" oder "
                <span class="badge status-ne">"nicht eingeordnet"</span>". Die Konfidenz "
                <span class="badge conf-hoch">"hoch"</span>", "
                <span class="badge conf-mittel">"mittel"</span>", "
                <span class="badge conf-niedrig">"niedrig"</span>" bewertet die Belastbarkeit der Belege. "
                "Im Dossier jeder Person stehen Begründung, Anmerkungen und Quellen."
            </p>
            <p>
                "Das ist keine objektive Vermessung. Es ist eine nachvollziehbare, mit Quellen belegte Einschätzung, "
                "die sich mit neuer Recherche ändern kann — und die man mit den Rohdaten im Notizbuch selbst "
                "überprüfen und anders auswerten kann."
            </p>

            <h2>"Was hier fehlt"</h2>
            <ul>
                <li>"Nur 30 der 307 Gäste haben alle drei Achsen. Nur sie erscheinen im 3D-Raum; auf den drei 2D-Projektionen sind alle Gäste mit dem jeweiligen Achsenpaar sichtbar, alle übrigen über Suche, Filter und die Gästeliste."</li>
                <li>"Fehlende Werte werden nie als 0 behandelt."</li>
                <li>"Außen- und Sicherheitspolitik ist keine eigene Achse, sondern ein Faktor für die drei Achsen, wo sie aussagekräftig ist. Weitere außen- und innenpolitische Einzelaussagen stehen als belegte Positionen (Stances) im Dossier."</li>
                <li>"Ein Podcast-Gast zu sein, heißt nicht, dass jemand zu jedem Thema spricht. Die Achsen fassen zusammen, was öffentlich belegt ist."</li>
            </ul>

            <h2>"Technik"</h2>
            <p>
                "Diese Seite ist statisch. SurrealDB 3.3 läuft als WebAssembly in einem Web-Worker, lädt den Korpus "
                "beim Besuch in den Arbeitsspeicher und wird danach für Gäste schreibgeschützt versiegelt. "
                "Das Notizbuch führt echtes SurrealQL gegen diese In-Memory-Datenbank aus; die Punktwolke zeichnet "
                "Plotly. Kein Server sieht deine Abfragen. Gebaut mit Leptos, nach dem Vorbild des "
                "Omdurman-Archivs und des bavovniatko-Explorers."
            </p>
            <h2>"Datenstand"</h2>
            <div class="chips wide">
                {move || {
                    let t = vd
                        .0
                        .get()
                        .and_then(Result::ok)
                        .map(|b| b.tables)
                        .unwrap_or_else(|| kb.tables.get());
                    t.into_iter().map(|(table, n)| view! {
                        <span class="chip">{format!("{table} {n}")}</span>
                    }).collect_view()
                }}
            </div>
        </article>
    }
}
