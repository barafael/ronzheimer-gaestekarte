//! Hash-Routen: jede Ansicht ist ein teilbarer Link, die Seite bleibt reines Static Hosting.
//! `#/`, `#/person/<key>`, `#/ungeskriptet`, `#/ungeskriptet/person/<key>`, `#/notebook?q=…`, `#/about`.

use leptos::prelude::*;
use wasm_bindgen::prelude::*;

#[derive(Debug, Clone, PartialEq)]
pub enum Route {
    Home,
    Person(String),
    Ungeskriptet,
    UngeskriptetPerson(String),
    Notebook(Option<String>),
    About,
}

fn decode(s: &str) -> String {
    js_sys::decode_uri_component(s)
        .ok()
        .and_then(|v| v.as_string())
        .unwrap_or_else(|| s.to_string())
}

fn encode(s: &str) -> String {
    js_sys::encode_uri_component(s).into()
}

/// Personenschlüssel, die gefahrlos in eine SurrealQL-Record-ID passen.
pub fn valid_key(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

pub fn parse(hash: &str) -> Route {
    let h = hash.trim_start_matches('#').trim_start_matches('/');
    let (path, query) = h.split_once('?').unwrap_or((h, ""));
    let (page, arg) = path
        .split_once('/')
        .map(|(p, a)| (p, Some(decode(a))))
        .unwrap_or((path, None));
    let arg = arg.filter(|a| !a.is_empty());
    match page {
        "" => Route::Home,
        "person" => arg
            .filter(|a| valid_key(a))
            .map(Route::Person)
            .unwrap_or(Route::Home),
        "ungeskriptet" => match arg.as_deref() {
            Some(rest) => match rest.strip_prefix("person/") {
                Some(k) if valid_key(k) => Route::UngeskriptetPerson(k.to_string()),
                _ => Route::Ungeskriptet,
            },
            None => Route::Ungeskriptet,
        },
        "notebook" => Route::Notebook(query.strip_prefix("q=").map(decode)),
        "about" => Route::About,
        _ => Route::Home,
    }
}

pub fn href(r: &Route) -> String {
    match r {
        Route::Home => "#/".into(),
        Route::Person(k) => format!("#/person/{}", encode(k)),
        Route::Ungeskriptet => "#/ungeskriptet".into(),
        Route::UngeskriptetPerson(k) => format!("#/ungeskriptet/person/{}", encode(k)),
        Route::Notebook(None) => "#/notebook".into(),
        Route::Notebook(Some(q)) => format!("#/notebook?q={}", encode(q)),
        Route::About => "#/about".into(),
    }
}

fn current_hash() -> String {
    web_sys::window()
        .and_then(|w| w.location().hash().ok())
        .unwrap_or_default()
}

/// Die aktuelle Route, synchron mit `hashchange`.
#[derive(Clone, Copy)]
pub struct Router(pub RwSignal<Route>);

impl Router {
    pub fn start() -> Router {
        let route = RwSignal::new(parse(&current_hash()));
        let on_change = Closure::<dyn FnMut()>::new(move || {
            route.set(parse(&current_hash()));
            if let Some(w) = web_sys::window() {
                w.scroll_to_with_x_and_y(0.0, 0.0);
            }
        });
        if let Some(w) = web_sys::window() {
            let _ = w
                .add_event_listener_with_callback("hashchange", on_change.as_ref().unchecked_ref());
        }
        on_change.forget();
        Router(route)
    }
}

/// URL aktualisieren, ohne Routenwechsel oder Verlaufseintrag.
pub fn replace(r: &Route) {
    if let Some(w) = web_sys::window() {
        let _ = w
            .history()
            .and_then(|h| h.replace_state_with_url(&JsValue::NULL, "", Some(&href(r))));
    }
}
