//! Die 3D-Punktwolke: drei Einordnungsachsen, filterbar nach Suche, Konfidenz und Status,
//! gezeichnet von Plotly (plot3d.js), mit Personendossier in der Seitenleiste.

use leptos::prelude::*;
use serde::Serialize;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;

use crate::Selection;
use crate::data::{self, Person, axis_word, signed};
use crate::dossier::Dossier;
use crate::kb::Kb;
use crate::router::{Route, href};

const CONFS: [(&str, &str); 4] = [
    ("hoch", "hoch"),
    ("mittel", "mittel"),
    ("niedrig", "niedrig"),
    ("ohne", "ohne Beleg"),
];
const STATUSES: [(&str, &str); 3] = [
    ("eingeordnet", "eingeordnet"),
    ("teilweise", "teilweise"),
    ("n.e.", "nicht eingeordnet"),
];

#[derive(Clone, PartialEq, Serialize)]
struct PlotPoint {
    id: String,
    name: String,
    x: i64,
    y: i64,
    z: i64,
    conf: &'static str,
    complete: bool,
    hover: String,
}

#[derive(Clone, PartialEq)]
struct ViewData {
    points: Vec<PlotPoint>,
    /// Wie viele Personen alle drei Achsen haben (unabhängig von Filtern).
    complete_total: usize,
    total: usize,
    matched: usize,
    /// Gefilterte Personen ohne alle drei Achsen, die nicht gezeichnet werden.
    hidden: Vec<Person>,
    conf_counts: [usize; 4],
    status_counts: [usize; 3],
}

impl Default for ViewData {
    fn default() -> Self {
        ViewData {
            points: vec![],
            complete_total: 0,
            total: 0,
            matched: 0,
            hidden: vec![],
            conf_counts: [0; 4],
            status_counts: [0; 3],
        }
    }
}

#[derive(Serialize)]
struct Opts {
    jitter: bool,
    selected: Option<String>,
}

fn conf_idx(c: &str) -> usize {
    match c {
        "hoch" => 0,
        "mittel" => 1,
        "niedrig" => 2,
        _ => 3,
    }
}

fn status_idx(s: &str) -> usize {
    match s {
        "eingeordnet" => 0,
        "teilweise" => 1,
        _ => 2,
    }
}

fn hover_for(p: &Person) -> String {
    let val = |axis: &str, v: Option<i64>| match v {
        Some(v) => format!("{} ({})", signed(v), axis_word(axis, v)),
        None => "— nicht belegbar".to_string(),
    };
    format!(
        "Links–Rechts: {}<br>Liberal–Autoritär: {}<br>Kollektiv–Individualistisch: {}<br>Konfidenz: {} · Status: {}",
        val("lr", p.lr),
        val("la", p.la),
        val("ki", p.ki),
        p.conf_label(),
        p.status_label()
    )
}

fn plot_point(p: &Person) -> PlotPoint {
    PlotPoint {
        id: p.id.clone(),
        name: p.name.clone(),
        x: p.lr.unwrap_or(0),
        y: p.la.unwrap_or(0),
        z: p.ki.unwrap_or(0),
        conf: p.conf_label(),
        complete: p.complete(),
        hover: hover_for(p),
    }
}

fn render_cloud(points: &[PlotPoint], selected: Option<String>, jitter: bool) {
    let Some(win) = web_sys::window() else { return };
    let Ok(f) = js_sys::Reflect::get(&win, &JsValue::from_str("rzCloudRender")) else {
        return;
    };
    let Ok(f) = f.dyn_into::<js_sys::Function>() else {
        return;
    };
    let points = serde_json::to_string(points).unwrap_or_else(|_| "[]".into());
    let opts = serde_json::to_string(&Opts { jitter, selected }).unwrap_or_else(|_| "{}".into());
    let _ = f.call2(
        &JsValue::NULL,
        &JsValue::from_str(&points),
        &JsValue::from_str(&opts),
    );
}

#[component]
pub fn Viewer() -> impl IntoView {
    let kb = expect_context::<Kb>();
    let selection = expect_context::<Selection>();
    let search = RwSignal::new(String::new());
    let conf = RwSignal::new([true; 4]);
    let status = RwSignal::new([true; 3]);
    let incomplete = RwSignal::new(false);
    let jitter = RwSignal::new(true);

    let data = LocalResource::new(move || {
        let ready = kb.ready.get();
        async move {
            if ready {
                let r = kb.query(data::LOAD_QUERY.to_string()).await;
                data::parse_people(&r)
            } else {
                Err(String::new())
            }
        }
    });

    let view = Memo::new(move |_| {
        let people = data.get().and_then(Result::ok).unwrap_or_default();
        let q = search.get().trim().to_lowercase();
        let cf = conf.get();
        let sf = status.get();
        let inc = incomplete.get();
        let mut v = ViewData {
            total: people.len(),
            ..Default::default()
        };
        for p in &people {
            v.conf_counts[conf_idx(&p.confidence)] += 1;
            v.status_counts[status_idx(&p.status)] += 1;
            if p.complete() {
                v.complete_total += 1;
            }
            if !q.is_empty() && !p.haystack().contains(&q) {
                continue;
            }
            if !cf[conf_idx(&p.confidence)] || !sf[status_idx(&p.status)] {
                continue;
            }
            v.matched += 1;
            if p.complete() || inc {
                v.points.push(plot_point(p));
            } else {
                v.hidden.push(p.clone());
            }
        }
        v
    });

    let selected_person = Memo::new(move |_| {
        let id = selection.0.get()?;
        let people = data.get()?;
        let people = people.ok()?;
        people.into_iter().find(|p| p.id == id)
    });

    let cloud_ref = NodeRef::<leptos::html::Div>::new();
    let cloud_ref2 = cloud_ref;
    Effect::new(move |_| {
        let v = view.get();
        if cloud_ref2.get().is_some() {
            render_cloud(&v.points, selection.0.get(), jitter.get());
        }
    });

    view! {
        <section class="viewer-page">
            <div class="page-head">
                <h1>"Drei Achsen, 307 Gäste"</h1>
                <p class="lede">
                    "Wo stehen die Menschen, die bei Paul Ronzheimer und Filipp Piatov zu Gast sind? "
                    "Jeder Punkt ist ein Gast, eingeordnet auf drei Achsen. Drehen mit der Maus, zoomen mit dem Rad, "
                    "Punkt anklicken für die Begründung."
                </p>
            </div>

            <div class="viewer-grid">
                <aside class="panel filters">
                    <div class="filter-block">
                        <label class="search">
                            <span>"Suche"</span>
                            <input type="search" placeholder="Name, Rolle, Stichwort …"
                                prop:value=move || search.get()
                                on:input=move |ev| search.set(event_target_value(&ev)) />
                        </label>
                    </div>
                    <div class="filter-block">
                        <h3>"Konfidenz"</h3>
                        {CONFS.into_iter().enumerate().map(|(i, (key, label))| view! {
                            <button class="chip-toggle" class:on=move || conf.get()[i]
                                on:click=move |_| conf.update(|c| c[i] = !c[i])>
                                <span class=format!("dot dot-{key}")></span>
                                <span>{label}</span>
                                <b>{move || view.get().conf_counts[i].to_string()}</b>
                            </button>
                        }).collect_view()}
                    </div>
                    <div class="filter-block">
                        <h3>"Status"</h3>
                        {STATUSES.into_iter().enumerate().map(|(i, (_, label))| view! {
                            <button class="chip-toggle" class:on=move || status.get()[i]
                                on:click=move |_| status.update(|s| s[i] = !s[i])>
                                <span>{label}</span>
                                <b>{move || view.get().status_counts[i].to_string()}</b>
                            </button>
                        }).collect_view()}
                    </div>
                    <div class="filter-block">
                        <label class="check">
                            <input type="checkbox"
                                prop:checked=move || incomplete.get()
                                on:change=move |ev| incomplete.set(event_target_checked(&ev)) />
                            <span>"Unvollständige als hohle Punkte bei 0 einblenden"</span>
                        </label>
                        <label class="check">
                            <input type="checkbox"
                                prop:checked=move || jitter.get()
                                on:change=move |ev| jitter.set(event_target_checked(&ev)) />
                            <span>"Punkte leicht versetzen (Jitter)"</span>
                        </label>
                        <p class="small muted">
                            "Nur Gäste mit allen drei Achsen stehen im Raum. Fehlende Werte sind "
                            <b>"nicht belegbar"</b>", nicht 0."
                        </p>
                    </div>
                    <div class="filter-block legend">
                        <h3>"Farbe = Konfidenz"</h3>
                        <div class="legend-row"><span class="dot dot-hoch"></span>"hoch"</div>
                        <div class="legend-row"><span class="dot dot-mittel"></span>"mittel"</div>
                        <div class="legend-row"><span class="dot dot-niedrig"></span>"niedrig"</div>
                        <div class="legend-row"><span class="dot dot-ohne"></span>"ohne Beleg / unvollständig"</div>
                    </div>
                </aside>

                <div class="panel chart-panel">
                    <div class="chart-head">
                        <div>
                            <h2>"Der Raum der Einordnungen"</h2>
                            <p class="small muted">
                                "Links–Rechts · Liberal–Autoritär · Kollektivistisch–Individualistisch, jeweils −2 … +2."
                            </p>
                        </div>
                        <div class="chart-stats">
                            {move || {
                                let v = view.get();
                                view! {
                                    <b>{format!("{}", v.points.len())}</b>
                                    <span>{format!("Punkte · {} von {} Gästen", v.matched, v.total)}</span>
                                }.into_any()
                            }}
                        </div>
                    </div>
                    <div id="cloud" class="cloud" node_ref=cloud_ref></div>
                    <p class="small muted chart-hint">
                        "Ziehen = drehen · Mausrad = zoomen · Punkt anklicken = Dossier. "
                        {move || {
                            let v = view.get();
                            if v.hidden.is_empty() {
                                ().into_any()
                            } else {
                                view! { <span>{format!("{} passende Gäste ohne alle drei Achsen sind ausgeblendet.", v.hidden.len())}</span> }.into_any()
                            }
                        }}
                    </p>
                    <details class="hidden-list">
                        <summary>
                            {move || {
                                let n = view.get().hidden.len();
                                format!("{n} Gäste ohne vollständige Achsen (nicht im 3D-Raum)")
                            }}
                        </summary>
                        <div class="chip-list">
                            {move || view.get().hidden.into_iter().map(|p| {
                                let id = p.id.clone();
                                let name = p.name.clone();
                                view! {
                                    <button class="name-chip" on:click=move |_| selection.0.set(Some(id.clone()))>
                                        {name}
                                    </button>
                                }
                            }).collect_view()}
                        </div>
                    </details>
                    {move || match data.get() {
                        Some(Err(e)) if !e.is_empty() => view! { <p class="error">{e}</p> }.into_any(),
                        _ => ().into_any(),
                    }}
                </div>

                <aside class="panel detail-panel">
                    {move || match selected_person.get() {
                        Some(p) => {
                            let name = p.name.clone();
                            let key = p.key.clone();
                            view! {
                                <div class="detail-head">
                                    <h2>{name}</h2>
                                    <button class="close" title="Auswahl aufheben"
                                        on:click=move |_| selection.0.set(None)>"×"</button>
                                </div>
                                <Dossier person=p link=false />
                                <p class="dossier-links">
                                    <a href=href(&Route::Person(key))>"Eigene Seite öffnen"</a>
                                </p>
                            }.into_any()
                        }
                        None => view! {
                            <div class="detail-help">
                                <h2>"Lesen"</h2>
                                <p class="small muted">
                                    "Ein Punkt ist ein Gast. Die Position ist die Einordnung, die Farbe die Konfidenz der Recherche. "
                                    "Klicke einen Punkt, um Identität, Begründung und Quellen zu sehen."
                                </p>
                                <h3>"Die Achsen"</h3>
                                <ul class="axis-help">
                                    <li><b>"Links ↔ Rechts"</b>" — −2 links, +2 rechts; wirtschafts- und gesellschaftspolitisch zusammen gedacht."</li>
                                    <li><b>"Liberal ↔ Autoritär"</b>" — −2 liberal, +2 autoritär bzw. ordnungsorientiert."</li>
                                    <li><b>"Kollektivistisch ↔ Individualistisch"</b>" — −2 kollektivistisch, +2 individualistisch, vor allem in Wirtschaft und Sozialem."</li>
                                    <li><b>"0"</b>" ist die Mitte, nicht „unbekannt“. Unbekannt ist "<code>"NONE"</code>" und erscheint hier gar nicht."</li>
                                </ul>
                                <h3>"Wie vollständig ist das?"</h3>
                                <p class="small muted">
                                    {move || {
                                        let v = view.get();
                                        format!("{} von {} Gästen haben alle drei Achsen. Nur diese stehen im 3D-Raum; alle übrigen findest du über Suche und Filter und in der Liste unter dem Diagramm.", v.complete_total, v.total)
                                    }}
                                </p>
                                <h3>"Weiterfragen"</h3>
                                <p class="small muted">
                                    "Im "<a href=href(&Route::Notebook(None))>"Notizbuch"</a>" läuft SurrealQL direkt im Browser — Beispiele sind dort hinterlegt."
                                </p>
                            </div>
                        }.into_any(),
                    }}
                </aside>
            </div>
        </section>
    }
}
