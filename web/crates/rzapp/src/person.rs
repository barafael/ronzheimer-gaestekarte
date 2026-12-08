//! Eine Personenseite mit vollständigem Dossier, verlinkbar als `#/person/<key>`.

use leptos::prelude::*;

use crate::ViewerData;
use crate::dossier::Dossier;
use crate::router::{Route, href};

#[component]
pub fn PersonPage(slug: String) -> impl IntoView {
    let vd = expect_context::<ViewerData>();
    let back = href(&Route::Home);
    view! {
        <article class="person-page">
            <p class="back"><a href=back>"← zurück zur Gästekarte"</a></p>
            {move || match vd.0.get() {
                None => view! { <p class="loading">"Daten laden …"</p> }.into_any(),
                Some(Err(e)) => view! { <p class="error">{e}</p> }.into_any(),
                Some(Ok(bundle)) => match bundle.people.into_iter().find(|p| p.key == slug) {
                    Some(p) => {
                        let name = p.name.clone();
                        view! {
                            <div class="page-head">
                                <h1>{name}</h1>
                                <p class="lede">"Ein Gast im Ronzheimer-Podcast, eingeordnet auf drei Achsen."</p>
                            </div>
                            <div class="panel person-card"><Dossier person=p link=false /></div>
                        }.into_any()
                    }
                    None => view! { <p class="error">{format!("Person `{slug}` nicht gefunden")}</p> }.into_any(),
                },
            }}
        </article>
    }
}
