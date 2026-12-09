//! Eine Personenseite mit vollständigem Dossier, verlinkbar als `#/person/<key>` bzw. `#/ungeskriptet/person/<key>`.

use leptos::prelude::*;

use crate::dossier::Dossier;
use crate::router::{Route, href};
use crate::{Podcast, UngeskriptetData, ViewerData};

#[component]
pub fn PersonPage(slug: String, #[prop(default = Podcast::Ronzheimer)] podcast: Podcast) -> impl IntoView {
    let vd = expect_context::<ViewerData>();
    let ud = expect_context::<UngeskriptetData>();
    let (back, back_label, lede, show_nb) = match podcast {
        Podcast::Ronzheimer => (
            href(&Route::Home),
            "← zurück zur Ronzheimer-Gästekarte",
            "Ein Gast im Ronzheimer-Podcast, eingeordnet auf drei Achsen.",
            true,
        ),
        Podcast::Ungeskriptet => (
            href(&Route::Ungeskriptet),
            "← zurück zur {ungeskriptet}-Gästekarte",
            "Ein Gast bei {ungeskriptet} (Ben Berndt), eingeordnet auf drei Achsen.",
            false,
        ),
    };
    view! {
        <article class="person-page">
            <p class="back"><a href=back>{back_label}</a></p>
            {move || {
                let res = match podcast {
                    Podcast::Ronzheimer => vd.0.get(),
                    Podcast::Ungeskriptet => ud.0.get(),
                };
                match res {
                    None => view! { <p class="loading">"Daten laden …"</p> }.into_any(),
                    Some(Err(e)) => view! { <p class="error">{e}</p> }.into_any(),
                    Some(Ok(bundle)) => match bundle.people.into_iter().find(|p| p.key == slug) {
                        Some(p) => {
                            let name = p.name.clone();
                            view! {
                                <div class="page-head">
                                    <h1>{name}</h1>
                                    <p class="lede">{lede}</p>
                                </div>
                                <div class="panel person-card"><Dossier person=p link=false show_notebook=show_nb /></div>
                            }.into_any()
                        }
                        None => view! { <p class="error">{format!("Person `{slug}` nicht gefunden")}</p> }.into_any(),
                    },
                }
            }}
        </article>
    }
}
