//! Eine Personenseite mit vollständigem Dossier, verlinkbar als `#/person/<key>`.

use leptos::prelude::*;

use crate::data;
use crate::dossier::Dossier;
use crate::kb::Kb;
use crate::router::{Route, href};

#[component]
pub fn PersonPage(slug: String) -> impl IntoView {
    let kb = expect_context::<Kb>();
    let k = slug.clone();
    let res = LocalResource::new(move || {
        let ready = kb.ready.get();
        let k = k.clone();
        async move {
            if ready {
                let r = kb.query(data::person_query(&k)).await;
                data::parse_one(&r, &k)
            } else {
                Err(String::new())
            }
        }
    });
    let back = href(&Route::Home);
    view! {
        <article class="person-page">
            <p class="back"><a href=back>"← zurück zur Punktwolke"</a></p>
            {move || match res.get() {
                None => view! { <p class="loading">"Die Datenbank lädt …"</p> }.into_any(),
                Some(Err(e)) if e.is_empty() => view! { <p class="loading">"Die Datenbank lädt …"</p> }.into_any(),
                Some(Err(e)) => view! { <p class="error">{e}</p> }.into_any(),
                Some(Ok(p)) => {
                    let name = p.name.clone();
                    view! {
                        <div class="page-head">
                            <h1>{name}</h1>
                            <p class="lede">"Ein Gast im Ronzheimer-Podcast, eingeordnet auf drei Achsen."</p>
                        </div>
                        <div class="panel person-card"><Dossier person=p link=false /></div>
                    }.into_any()
                }
            }}
        </article>
    }
}
