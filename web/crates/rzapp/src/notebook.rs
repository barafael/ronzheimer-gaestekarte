//! Das Notizbuch: SurrealQL gegen den Korpus (schreibgeschützt), mit einer Galerie von
//! Beispielabfragen. Strg+Enter führt aus.

use leptos::prelude::*;
use leptos::task::spawn_local;

use rzcore::gallery::GALLERY;

use crate::kb::{Kb, QueryResult};
use crate::router::{Route, href, replace};
use crate::ui::{highlight, value_view};

#[component]
pub fn Notebook(initial: Option<String>) -> impl IntoView {
    let kb = expect_context::<Kb>();
    kb.ensure_started();
    let src = RwSignal::new(initial.unwrap_or_else(|| GALLERY[0].1.to_string()));
    let result: RwSignal<Option<QueryResult>> = RwSignal::new(None);
    let busy = RwSignal::new(false);

    let run = move || {
        let q = src.get_untracked();
        replace(&Route::Notebook(Some(q.clone())));
        busy.set(true);
        spawn_local(async move {
            let r = kb.query(q).await;
            result.set(Some(r));
            busy.set(false);
        });
    };
    Effect::new(move |_| {
        if kb.ready.get() {
            run();
        }
    });

    view! {
        <section class="notebook-page">
            <div class="page-head">
                <h1>"Das Notizbuch"</h1>
                <p class="lede">
                    "Frag die Gästekarte in SurrealQL. Die Datenbank läuft in deinem Browser und ist schreibgeschützt: "
                    "Schreibversuche ändern nichts. Die Abfrage steht in der URL und ist teilbar."
                </p>
            </div>
            <div class="notebook">
                <div class="editor panel">
                    <div class="code-edit">
                        <pre class="sql hl" aria-hidden="true">{move || highlight(&src.get())}</pre>
                        <textarea spellcheck="false" autocapitalize="off" autocomplete="off"
                            prop:value=move || src.get()
                            on:input=move |ev| src.set(event_target_value(&ev))
                            on:keydown=move |ev: web_sys::KeyboardEvent| {
                                if ev.key() == "Enter" && (ev.ctrl_key() || ev.meta_key()) {
                                    ev.prevent_default();
                                    run();
                                }
                            }></textarea>
                    </div>
                    <div class="q-actions">
                        <button on:click=move |_| run() disabled=move || busy.get()>
                            {move || if busy.get() { "läuft …" } else { "ausführen (Strg+Enter)" }}
                        </button>
                        <span class="small muted">"Beispiele rechts anklicken — sie ersetzen den Editor und laufen sofort."</span>
                    </div>
                    <div class="results">
                        {move || result.get().map(|r| {
                            let ms = r.ms;
                            let err = r.error.clone();
                            let n = r.statements.len();
                            view! {
                                <p class="small muted">{format!("{n} Anweisung(en) · {ms:.1} ms")}</p>
                                {err.map(|e| view! { <p class="error">{e}</p> })}
                                {r.statements.into_iter().enumerate().map(|(i, s)| view! {
                                    <div class="statement">
                                        {(n > 1).then(|| view! { <p class="small muted">{format!("Anweisung {}", i + 1)}</p> })}
                                        {match s.error {
                                            Some(e) => view! { <p class="error">{e}</p> }.into_any(),
                                            None => value_view(&s.result),
                                        }}
                                    </div>
                                }).collect_view()}
                            }
                        })}
                    </div>
                </div>
                <aside class="gallery panel">
                    <h2>"Beispielabfragen"</h2>
                    <ul>
                        {GALLERY.iter().map(|(q, sql)| {
                            let sql = sql.to_string();
                            view! {
                                <li>
                                    <button class="link" on:click=move |_| { src.set(sql.clone()); run(); }>
                                        {*q}
                                    </button>
                                </li>
                            }
                        }).collect_view()}
                    </ul>
                    <h2>"Der Korpus"</h2>
                    <dl class="tiny-schema">
                        <dt>"person"</dt>
                        <dd>"493 Gäste (beide Podcasts): name, identity, affiliation, status, lr, la, ki, confidence"</dd>
                        <dt>"episode"</dt>
                        <dd>"963 Folgen (podcast: ronzheimer | ungeskriptet): date, title, description, url"</dd>
                        <dt>"appeared_in"</dt>
                        <dd>"844 Kanten: in → person, out → episode"</dd>
                        <dt>"assessment"</dt>
                        <dd>"1107 Bewertungen (Runde 1–3): evidence, note, sources, Float-Achsen"</dd>
                        <dt>"stance"</dt>
                        <dd>"1716 Einzelpositionen: person, round, topic, axis, value, position, date, source"</dd>
                    </dl>
                    <p class="small muted">
                        "Welche Tabellen geladen sind, zeigt die Fußzeile. Die Einordnung erklärt die "
                        <a href=href(&Route::About)>"Über-Seite"</a>"."
                    </p>
                </aside>
            </div>
        </section>
    }
}
