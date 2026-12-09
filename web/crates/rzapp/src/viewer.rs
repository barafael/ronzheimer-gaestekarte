//! Die Gästekarte: 2D-Projektionen und 3D-Punktwolke der drei Einordnungsachsen,
//! filterbar nach Suche, Konfidenz und Status, mit live durchsuchbarer Gästeliste und Dossier.

use leptos::prelude::*;
use serde::Serialize;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;

use crate::data::{Person, axis_word, signed};
use crate::dossier::Dossier;
use crate::router::{Route, href};
use crate::{Podcast, Selection, UngeskriptetData, ViewerData};

const CONFS: [(&str, &str); 4] = [
    ("hoch", "hoch"),
    ("mittel", "mittel"),
    ("niedrig", "niedrig"),
    ("ohne", "ohne Beleg"),
];

const STATUSES: [(&str, &str); 3] = [
    ("eingeordnet", "eingeordnet"),
    ("teilweise", "teilweise"),
    ("n.e.", "n. e."),
];

const MODES: [(&str, &str, &str); 4] = [
    ("lr_la", "L–R × L–A", "Links–Rechts gegen Liberal–Autoritär"),
    ("lr_ki", "L–R × K–I", "Links–Rechts gegen Kollektiv–Individualistisch"),
    ("la_ki", "L–A × K–I", "Liberal–Autoritär gegen Kollektiv–Individualistisch"),
    ("3d", "3D-Raum", "Alle drei Achsen im drehbaren Raum"),
];

#[derive(Clone, PartialEq, Serialize)]
struct PlotPoint {
    id: String,
    name: String,
    x: f64,
    y: f64,
    z: f64,
    conf: &'static str,
    hover: String,
}

#[derive(Clone, PartialEq, Default)]
struct ViewData {
    points: Vec<PlotPoint>,
    matched: Vec<Person>,
    total: usize,
    conf_counts: [usize; 4],
    status_counts: [usize; 3],
}

#[derive(Serialize)]
struct Opts {
    mode: &'static str,
    jitter: bool,
    labels: bool,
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

fn visible_in_mode(p: &Person, mode: &str) -> bool {
    match mode {
        "lr_la" => p.lr.is_some() && p.la.is_some(),
        "lr_ki" => p.lr.is_some() && p.ki.is_some(),
        "la_ki" => p.la.is_some() && p.ki.is_some(),
        "3d" => p.complete(),
        _ => p.complete(),
    }
}

fn hover_for(p: &Person) -> String {
    let val = |axis: &str, v: Option<f64>| match v {
        Some(v) => format!("{} ({})", signed(v), axis_word(axis, v)),
        None => "—".to_string(),
    };
    format!(
        "Links–Rechts: {}<br>Liberal–Autoritär: {}<br>Kollektiv–Individualistisch: {}<br>Konfidenz: {}",
        val("lr", p.lr),
        val("la", p.la),
        val("ki", p.ki),
        p.conf_label(),
    )
}

fn plot_point(p: &Person) -> PlotPoint {
    PlotPoint {
        id: p.id.clone(),
        name: p.name.clone(),
        x: p.lr.unwrap_or(0.0),
        y: p.la.unwrap_or(0.0),
        z: p.ki.unwrap_or(0.0),
        conf: p.conf_label(),
        hover: hover_for(p),
    }
}

fn render_cloud(
    el: &web_sys::HtmlDivElement,
    points: &[PlotPoint],
    mode: &'static str,
    selected: Option<String>,
    jitter: bool,
    labels: bool,
) {
    let Some(win) = web_sys::window() else { return };
    let Ok(f) = js_sys::Reflect::get(&win, &JsValue::from_str("rzCloudRender")) else {
        return;
    };
    let Ok(f) = f.dyn_into::<js_sys::Function>() else {
        return;
    };
    let points = serde_json::to_string(points).unwrap_or_else(|_| "[]".into());
    let opts = serde_json::to_string(&Opts {
        mode,
        jitter,
        labels,
        selected,
    })
    .unwrap_or_else(|_| "{}".into());
    let _ = f.call3(
        &JsValue::NULL,
        el.as_ref(),
        &JsValue::from_str(&points),
        &JsValue::from_str(&opts),
    );
}

fn truncate(s: &str, max: usize) -> String {
    let mut chars = s.chars();
    let head: String = chars.by_ref().take(max).collect();
    if chars.next().is_some() {
        format!("{head}…")
    } else {
        head
    }
}

#[component]
pub fn Viewer(#[prop(default = Podcast::Ronzheimer)] podcast: Podcast) -> impl IntoView {
    let vd = expect_context::<ViewerData>();
    let ud = expect_context::<UngeskriptetData>();
    let selection = expect_context::<Selection>();
    let search = RwSignal::new(String::new());
    let conf = RwSignal::new([true; 4]);
    let status = RwSignal::new([true; 3]);
    let mode = RwSignal::new("lr_la");
    let jitter = RwSignal::new(true);
    let labels = RwSignal::new(true);

    let bundle = move || match podcast {
        Podcast::Ronzheimer => vd.0.get(),
        Podcast::Ungeskriptet => ud.0.get(),
    };

    let has_active_filter = Memo::new(move |_| {
        !search.get().trim().is_empty()
            || conf.get().iter().any(|&b| !b)
            || status.get().iter().any(|&b| !b)
    });

    let view = Memo::new(move |_| {
        let people = bundle()
            .and_then(Result::ok)
            .map(|b| b.people)
            .unwrap_or_default();
        let q = search.get().trim().to_lowercase();
        let cf = conf.get();
        let sf = status.get();
        let m = mode.get();
        let mut v = ViewData {
            total: people.len(),
            ..Default::default()
        };
        let mut on_chart = Vec::new();
        let mut off_chart = Vec::new();

        for p in &people {
            v.conf_counts[conf_idx(&p.confidence)] += 1;
            v.status_counts[status_idx(&p.status)] += 1;
            if !q.is_empty() && !p.haystack().contains(&q) {
                continue;
            }
            if !cf[conf_idx(&p.confidence)] || !sf[status_idx(&p.status)] {
                continue;
            }
            if visible_in_mode(p, m) {
                v.points.push(plot_point(p));
                on_chart.push(p.clone());
            } else {
                off_chart.push(p.clone());
            }
        }
        // Show guests visible in the active projection first, then partial/n.e.
        on_chart.extend(off_chart);
        v.matched = on_chart;
        v
    });

    let selected_person = Memo::new(move |_| {
        let id = selection.0.get()?;
        let people = bundle()?.ok()?.people;
        people.into_iter().find(|p| p.id == id)
    });

    let cloud_ref = NodeRef::<leptos::html::Div>::new();
    let cloud_ref2 = cloud_ref;
    Effect::new(move |_| {
        let v = view.get();
        let m = mode.get();
        let sel = selection.0.get();
        let jit = jitter.get();
        let lbl = labels.get();
        if let Some(el) = cloud_ref2.get() {
            render_cloud(&el, &v.points, m, sel, jit, lbl);
        }
    });

    let reset_filters = move |_| {
        search.set(String::new());
        conf.set([true; 4]);
        status.set([true; 3]);
    };

    let (page_title, page_lede, show_nb) = match podcast {
        Podcast::Ronzheimer => (
            "Ronzheimer — 307 Gäste",
            "Politische Einordnung der Gäste von Paul Ronzheimer und Filipp Piatov (2025/2026) — mit Quellen, Begründung und eigener Datenbank im Browser.",
            true,
        ),
        Podcast::Ungeskriptet => (
            "{ungeskriptet} — 198 Gäste",
            "Politische Einordnung der Gäste von Ben Berndt ({ungeskriptet}, 2025/2026) auf denselben drei Achsen — unabhängig recherchiert und blind-auditiert.",
            true,
        ),
    };

    view! {
        <section class="viewer-page">
            <div class="page-head compact">
                <h1>{page_title}</h1>
                <p class="lede">{page_lede}</p>
            </div>

            <div class="toolbar panel">
                <div class="search-wrap">
                    <input
                        type="search"
                        placeholder="Name, Rolle, Partei …"
                        prop:value=move || search.get()
                        on:input=move |ev| search.set(event_target_value(&ev))
                    />
                </div>
                <div class="filter-group" role="group" aria-label="Konfidenz filtern">
                    <span class="group-label">"Konfidenz"</span>
                    {CONFS.into_iter().enumerate().map(|(i, (key, label))| view! {
                        <button
                            class="pill-toggle"
                            class:on=move || conf.get()[i]
                            on:click=move |_| conf.update(|c| c[i] = !c[i])
                        >
                            <span class=format!("dot dot-{key}")></span>
                            <span>{label}</span>
                            <b>{move || view.get().conf_counts[i].to_string()}</b>
                        </button>
                    }).collect_view()}
                </div>
                <div class="filter-group" role="group" aria-label="Status filtern">
                    <span class="group-label">"Status"</span>
                    {STATUSES.into_iter().enumerate().map(|(i, (_, label))| view! {
                        <button
                            class="pill-toggle"
                            class:on=move || status.get()[i]
                            on:click=move |_| status.update(|s| s[i] = !s[i])
                        >
                            <span>{label}</span>
                            <b>{move || view.get().status_counts[i].to_string()}</b>
                        </button>
                    }).collect_view()}
                </div>
                {move || has_active_filter.get().then(|| view! {
                    <button class="reset-btn" on:click=reset_filters>"Zurücksetzen"</button>
                })}
            </div>

            <div class="workspace-grid">
                <div class="panel chart-panel">
                    <div class="chart-bar">
                        <div class="mode-tabs" role="tablist" aria-label="Ansicht wählen">
                            {MODES.into_iter().map(|(id, short, title)| view! {
                                <button
                                    class="mode-tab"
                                    class:active=move || mode.get() == id
                                    title=title
                                    on:click=move |_| mode.set(id)
                                >
                                    {short}
                                </button>
                            }).collect_view()}
                        </div>
                        <div class="chart-controls">
                            <button
                                class="mini-toggle"
                                class:on=move || labels.get()
                                title="Nachnamen an den Punkten anzeigen"
                                on:click=move |_| labels.update(|b| *b = !*b)
                            >
                                "Namen"
                            </button>
                            <button
                                class="mini-toggle"
                                class:on=move || jitter.get()
                                title="Punkte auf derselben Koordinate ringförmig entzerren"
                                on:click=move |_| jitter.update(|b| *b = !*b)
                            >
                                "Entzerren"
                            </button>
                            <span class="chart-count">
                                {move || {
                                    let v = view.get();
                                    let unit = if mode.get() == "3d" { "im 3D-Raum" } else { "auf Karte" };
                                    format!("{} {}", v.points.len(), unit)
                                }}
                            </span>
                        </div>
                    </div>

                    <div id="cloud" class="cloud" node_ref=cloud_ref></div>

                    <div class="chart-foot small muted">
                        <span>
                            {move || if mode.get() == "3d" {
                                "Ziehen = drehen · Mausrad = zoomen · Punkt anklicken = Dossier."
                            } else {
                                "Punkt anklicken = Dossier · 0 = Mitte · fehlende Werte erscheinen nicht auf der Karte."
                            }}
                        </span>
                        <span class="foot-note">
                            {move || {
                                let v = view.get();
                                let off = v.matched.len().saturating_sub(v.points.len());
                                if off > 0 {
                                    format!("{off} weitere Treffer rechts in der Liste")
                                } else {
                                    String::new()
                                }
                            }}
                        </span>
                    </div>

                    {move || match bundle() {
                        Some(Err(e)) if !e.is_empty() => view! { <p class="error">{e}</p> }.into_any(),
                        _ => ().into_any(),
                    }}
                </div>

                <aside class="panel inspector-panel">
                    {move || match selected_person.get() {
                        Some(p) => {
                            let name = p.name.clone();
                            let key = p.key.clone();
                            let count = view.get().matched.len();
                            let person_href = match podcast {
                                Podcast::Ronzheimer => href(&Route::Person(key)),
                                Podcast::Ungeskriptet => href(&Route::UngeskriptetPerson(key)),
                            };
                            view! {
                                <div class="inspector-nav">
                                    <button class="back-btn" on:click=move |_| selection.0.set(None)>
                                        {format!("← Alle Gäste ({count})")}
                                    </button>
                                    <a class="ext-link" href=person_href>"Eigene Seite ↗"</a>
                                </div>
                                <div class="inspector-body">
                                    <h2 class="dossier-title">{name}</h2>
                                    <Dossier person=p link=false show_notebook=show_nb />
                                </div>
                            }.into_any()
                        }
                        None => {
                            let v = view.get();
                            let m = mode.get();
                            let shown = v.matched.len();
                            let total = v.total;
                            view! {
                                <div class="list-head">
                                    <div>
                                        <h2>"Gäste"</h2>
                                        <p class="small muted">"Punkt oder Eintrag anklicken für Begründung & Quellen."</p>
                                    </div>
                                    <span class="list-count">{format!("{shown} / {total}")}</span>
                                </div>
                                <div class="guest-list">
                                    {if v.matched.is_empty() {
                                        view! { <p class="empty-state small muted">"Keine Gäste für diese Filter."</p> }.into_any()
                                    } else {
                                        v.matched.into_iter().map(|p| {
                                            let id = p.id.clone();
                                            let name = p.name.clone();
                                            let role = truncate(&p.identity, 68);
                                            let conf_k = p.conf_label();
                                            let on_map = visible_in_mode(&p, m);
                                            let lr = p.lr;
                                            let la = p.la;
                                            let ki = p.ki;
                                            let has_any = lr.is_some() || la.is_some() || ki.is_some();
                                            view! {
                                                <button
                                                    class="guest-row"
                                                    class:on-map=on_map
                                                    on:click=move |_| selection.0.set(Some(id.clone()))
                                                >
                                                    <div class="guest-row-top">
                                                        <span class=format!("dot dot-{conf_k}")></span>
                                                        <span class="guest-name">{name}</span>
                                                        <span class="guest-axes">
                                                            {if has_any {
                                                                view! {
                                                                    <>
                                                                        {lr.map(|v| view! { <span class="ax-pill">{format!("LR {}", signed(v))}</span> })}
                                                                        {la.map(|v| view! { <span class="ax-pill">{format!("LA {}", signed(v))}</span> })}
                                                                        {ki.map(|v| view! { <span class="ax-pill">{format!("KI {}", signed(v))}</span> })}
                                                                    </>
                                                                }.into_any()
                                                            } else {
                                                                view! { <span class="ax-pill muted-pill">"n. e."</span> }.into_any()
                                                            }}
                                                        </span>
                                                    </div>
                                                    {(!role.is_empty()).then(|| view! {
                                                        <div class="guest-role">{role}</div>
                                                    })}
                                                </button>
                                            }
                                        }).collect_view().into_any()
                                    }}
                                </div>
                            }.into_any()
                        }
                    }}
                </aside>
            </div>
        </section>
    }
}
