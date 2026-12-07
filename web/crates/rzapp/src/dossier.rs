//! Ein Personendossier: Identität, Einordnung, Belege und Quellen. Wird in der Seitenleiste der
//! Punktwolke und auf der eigenen Personenseite benutzt.

use leptos::prelude::*;

use crate::data::{Person, axis_word, signed};
use crate::router::{Route, href};

fn axis_row(label: &'static str, axis: &'static str, v: Option<i64>) -> AnyView {
    match v {
        Some(v) => {
            let pct = (v + 2) as f64 / 4.0 * 100.0;
            view! {
                <div class="axis-row">
                    <div class="axis-label">{label}</div>
                    <div class="axis-track">
                        <span class="axis-zero"></span>
                        <span class="axis-dot" style=format!("left:{pct:.0}%")></span>
                    </div>
                    <div class="axis-value">
                        <b>{signed(v)}</b>
                        <span>{axis_word(axis, v)}</span>
                    </div>
                </div>
            }
            .into_any()
        }
        None => view! {
            <div class="axis-row missing">
                <div class="axis-label">{label}</div>
                <div class="axis-track empty"></div>
                <div class="axis-value"><b>"—"</b><span>"nicht belegbar"</span></div>
            </div>
        }
        .into_any(),
    }
}

#[component]
pub fn Dossier(person: Person, #[prop(default = true)] link: bool) -> impl IntoView {
    let conf = person.conf_label();
    let status = person.status_label();
    let identity = person.identity.clone();
    let affiliation = person.affiliation.clone();
    let evidence = person.evidence.clone();
    let note = person.note.clone();
    let sources = person
        .sources
        .iter()
        .filter(|s| s.starts_with("http"))
        .cloned()
        .collect::<Vec<_>>();
    let key = person.key.clone();
    let query = format!(
        "SELECT * FROM person:`{key}`;\nSELECT * FROM assessment WHERE person = person:`{key}` AND round = \"web_r1\";"
    );
    let notebook = href(&Route::Notebook(Some(query)));

    view! {
        <div class="dossier">
            <div class="badges">
                <span class=format!("badge status-{}", person.status.replace('.', ""))>{status}</span>
                <span class=format!("badge conf-{conf}")>{format!("Konfidenz {conf}")}</span>
                {person.identity_uncertain.then(|| view! { <span class="badge warn">"Identität unsicher"</span> })}
            </div>
            <p class="identity">{identity}</p>
            {(!affiliation.is_empty()).then(|| view! {
                <p class="affiliation"><span class="k">"Partei / Umfeld"</span> {affiliation}</p>
            })}
            <div class="axes">
                {axis_row("Links ↔ Rechts", "lr", person.lr)}
                {axis_row("Liberal ↔ Autoritär", "la", person.la)}
                {axis_row("Kollektiv ↔ Individualistisch", "ki", person.ki)}
            </div>
            <div class="evidence">
                <h4>"Begründung"</h4>
                <p>{evidence}</p>
            </div>
            {(!note.is_empty()).then(|| view! {
                <div class="note"><h4>"Anmerkung"</h4><p>{note}</p></div>
            })}
            {(!sources.is_empty()).then(|| view! {
                <div class="sources">
                    <h4>{format!("Quellen ({})", sources.len())}</h4>
                    <ul>
                        {sources.into_iter().map(|s| {
                            let label = s
                                .trim_start_matches("https://")
                                .trim_start_matches("http://")
                                .trim_end_matches('/')
                                .to_string();
                            view! { <li><a href=s.clone() target="_blank" rel="noopener noreferrer">{label}</a></li> }
                        }).collect_view()}
                    </ul>
                </div>
            })}
            {link.then(|| view! {
                <p class="dossier-links">
                    <a href=href(&Route::Person(person.key.clone()))>"Eigene Seite"</a>
                    " · "
                    <a href=notebook>"Diese Person im Notizbuch abfragen"</a>
                </p>
            })}
        </div>
    }
}
