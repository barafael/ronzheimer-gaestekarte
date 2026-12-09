//! Ein Personendossier: Identität, Einordnung, Belege und Quellen. Wird in der Seitenleiste der
//! Punktwolke und auf der eigenen Personenseite benutzt.

use leptos::prelude::*;

use crate::data::{Person, axis_short, axis_word, signed, topic_label};
use crate::router::{Route, href};

fn axis_row(
    label: &'static str,
    low: &'static str,
    high: &'static str,
    axis: &'static str,
    v: Option<f64>,
) -> AnyView {
    match v {
        Some(v) => {
            let pct = ((v + 2.0) / 4.0 * 100.0).clamp(0.0, 100.0);
            view! {
                <div class="axis-row">
                    <div class="axis-top">
                        <span class="axis-label">{label}</span>
                        <span class="axis-value">
                            <b>{signed(v)}</b>
                            <span>{axis_word(axis, v)}</span>
                        </span>
                    </div>
                    <div class="axis-track">
                        <span class="axis-tick" style="left:0%"></span>
                        <span class="axis-tick" style="left:25%"></span>
                        <span class="axis-zero"></span>
                        <span class="axis-tick" style="left:75%"></span>
                        <span class="axis-tick" style="left:100%"></span>
                        <span class="axis-dot" style=format!("left:{pct:.1}%")></span>
                    </div>
                    <div class="axis-poles">
                        <span>{low}</span>
                        <span>{high}</span>
                    </div>
                </div>
            }
            .into_any()
        }
        None => view! {
            <div class="axis-row missing">
                <div class="axis-top">
                    <span class="axis-label">{label}</span>
                    <span class="axis-value"><b>"—"</b><span>"nicht belegbar"</span></span>
                </div>
                <div class="axis-track empty"></div>
            </div>
        }
        .into_any(),
    }
}

/// Google-Grounding-Weiterleitungen, die sich nicht mehr auflösen ließen (HTTP 404).
/// Alle auflösbaren wurden in den Rohdaten durch ihre Ziel-URL ersetzt.
fn is_expired_redirect(url: &str) -> bool {
    url.starts_with("https://vertexaisearch.cloud.google.com/grounding-api-redirect/")
}

const EXPIRED_TITLE: &str =
    "Ursprünglicher Suchlink (Google-Grounding-Weiterleitung) ist abgelaufen und nicht mehr auflösbar";

fn short_source_label(url: &str) -> String {
    let stripped = url
        .trim_start_matches("https://")
        .trim_start_matches("http://")
        .trim_start_matches("www.")
        .trim_end_matches('/');
    let (host, rest) = stripped.split_once('/').unwrap_or((stripped, ""));
    if rest.is_empty() {
        return host.to_string();
    }
    let clean_rest: String = rest.chars().take(38).collect();
    if rest.chars().count() > 38 {
        format!("{host}/{clean_rest}…")
    } else {
        format!("{host}/{clean_rest}")
    }
}

#[component]
pub fn Dossier(
    person: Person,
    #[prop(default = true)] link: bool,
    #[prop(default = true)] show_notebook: bool,
) -> impl IntoView {
    let conf = person.conf_label();
    let status = person.status_label();
    let identity = person.identity.clone();
    let affiliation = person.affiliation.clone();
    let evidence = person.evidence.clone();
    let note = person.note.clone();
    let stances = person.stances.clone();
    let sources = person
        .sources
        .iter()
        .filter(|s| s.starts_with("http"))
        .cloned()
        .collect::<Vec<_>>();
    let key = person.key.clone();
    let query = format!(
        "SELECT * FROM person:`{key}`;\nSELECT * FROM assessment WHERE person = person:`{key}`;\nSELECT * FROM stance WHERE person = person:`{key}`;"
    );
    let notebook = href(&Route::Notebook(Some(query)));

    view! {
        <div class="dossier">
            <div class="badges">
                <span class=format!("badge status-{}", person.status.replace('.', ""))>{status}</span>
                <span class=format!("badge conf-{conf}")>
                    <span class=format!("dot dot-{conf}")></span>
                    {format!("Konfidenz: {conf}")}
                </span>
                {person.identity_uncertain.then(|| view! { <span class="badge warn">"Identität unsicher"</span> })}
            </div>
            <p class="identity">{identity}</p>
            {(!affiliation.is_empty()).then(|| view! {
                <p class="affiliation"><span class="k">"Partei / Umfeld"</span> {affiliation}</p>
            })}
            <div class="axes">
                {axis_row("Links ↔ Rechts", "links (−2)", "rechts (+2)", "lr", person.lr)}
                {axis_row("Liberal ↔ Autoritär", "liberal (−2)", "autoritär (+2)", "la", person.la)}
                {axis_row("Kollektiv ↔ Individualistisch", "kollektiv (−2)", "individualistisch (+2)", "ki", person.ki)}
            </div>
            {(!evidence.is_empty()).then(|| view! {
                <div class="evidence">
                    <h4>"Begründung"</h4>
                    <p>{evidence}</p>
                </div>
            })}
            {(!stances.is_empty()).then(|| view! {
                <div class="stances">
                    <h4>{format!("Belegte Positionen ({})", stances.len())}</h4>
                    <ul class="stance-list">
                        {stances.into_iter().map(|st| {
                            let topic = topic_label(&st.topic);
                            let ax_badge = st.axis.as_deref().zip(st.value).map(|(a, v)| {
                                format!("{} {}", axis_short(a), signed(v))
                            });
                            let src = st.source.filter(|u| u.starts_with("http"));
                            view! {
                                <li class="stance-item">
                                    <div class="stance-meta">
                                        <span class="topic-tag">{topic}</span>
                                        {ax_badge.map(|b| view! { <span class="ax-pill">{b}</span> })}
                                        {st.date.map(|d| view! { <span class="stance-date">{d}</span> })}
                                        {src.map(|u| if is_expired_redirect(&u) {
                                            view! { <span class="stance-src expired" title=EXPIRED_TITLE>"Quelle abgelaufen"</span> }.into_any()
                                        } else {
                                            view! {
                                                <a class="stance-src" href=u target="_blank" rel="noopener noreferrer">"Quelle ↗"</a>
                                            }.into_any()
                                        })}
                                    </div>
                                    <p class="stance-pos">{st.position}</p>
                                    {st.quote.map(|q| view! { <blockquote class="stance-quote">{format!("„{q}“")}</blockquote> })}
                                </li>
                            }
                        }).collect_view()}
                    </ul>
                </div>
            })}
            {(!note.is_empty()).then(|| view! {
                <div class="note"><h4>"Anmerkung"</h4><p>{note}</p></div>
            })}
            {(!sources.is_empty()).then(|| view! {
                <div class="sources">
                    <h4>{format!("Quellen ({})", sources.len())}</h4>
                    <ul>
                        {sources.into_iter().map(|s| {
                            if is_expired_redirect(&s) {
                                return view! { <li class="expired" title=EXPIRED_TITLE>"Suchlink abgelaufen"</li> }.into_any();
                            }
                            let label = short_source_label(&s);
                            view! { <li><a href=s.clone() title=s.clone() target="_blank" rel="noopener noreferrer">{label}</a></li> }.into_any()
                        }).collect_view()}
                    </ul>
                </div>
            })}
            {(link || show_notebook).then(|| view! {
                <p class="dossier-links">
                    {link.then(|| view! {
                        <a href=href(&Route::Person(person.key.clone()))>"Eigene Seite"</a>
                    })}
                    {(link && show_notebook).then(|| " · ")}
                    {show_notebook.then(|| view! {
                        <a href=notebook>"Im Notizbuch abfragen"</a>
                    })}
                </p>
            })}
        </div>
    }
}
