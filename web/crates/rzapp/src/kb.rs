//! Client für den Korpus-Worker (crates/rzworker): startet ihn bei Bedarf (z. B. im Notizbuch),
//! verfolgt das Laden und macht aus seinen Antworten Futures.

use std::cell::RefCell;
use std::collections::HashMap;

use futures::channel::oneshot;
use leptos::prelude::*;
pub use rzcore::QueryResult;
use rzcore::{Manifest, Progress, Reply, Request, Tables};
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::{MessageEvent, Worker};

#[derive(Debug, Clone, PartialEq)]
pub enum Status {
    Idle,
    Loading(Progress),
    Ready {
        manifest: Manifest,
        tables: Tables,
        ms: f64,
    },
    Failed(String),
}

#[derive(Clone, Copy)]
pub struct Kb {
    pub status: RwSignal<Status>,
    /// Ob der Korpus geladen ist; ändert sich genau einmal.
    pub ready: Memo<bool>,
    /// Datensatzzahlen je Tabelle, sobald geladen.
    pub tables: RwSignal<Tables>,
}

struct Inner {
    worker: Worker,
    next_id: u64,
    pending: HashMap<u64, oneshot::Sender<QueryResult>>,
}

/// Von web/build.sh gesetzt (Datensatzversion); „dev“ bei lokalen Builds.
pub const BUILD: &str = match option_env!("RZ_BUILD") {
    Some(b) => b,
    None => "dev",
};

thread_local! {
    static INNER: RefCell<Option<Inner>> = const { RefCell::new(None) };
}

impl Kb {
    /// Erzeugt das Handle im Zustand `Idle`, ohne den schweren SurrealDB-Worker sofort zu starten.
    pub fn new() -> Kb {
        let status = RwSignal::new(Status::Idle);
        Kb {
            status,
            ready: Memo::new(move |_| status.with(|s| matches!(s, Status::Ready { .. }))),
            tables: RwSignal::new(Tables::new()),
        }
    }

    /// Startet den SurrealDB-Worker genau einmal (idempotent).
    pub fn ensure_started(&self) {
        let already = INNER.with(|i| i.borrow().is_some());
        if already {
            return;
        }
        let kb = *self;
        kb.status.set(Status::Loading(Progress {
            file: "wasm".into(),
            done_bytes: 0,
            total_bytes: 1,
            ms: 0.0,
        }));
        let worker = Worker::new(&format!("./rzworker_loader.js?v={BUILD}"))
            .expect("Datenbank-Worker starten");
        let onmessage = Closure::<dyn FnMut(MessageEvent)>::new(move |ev: MessageEvent| {
            let Some(text) = ev.data().as_string() else {
                return;
            };
            let reply = match serde_json::from_str::<Reply>(&text) {
                Ok(r) => r,
                Err(e) => {
                    return kb
                        .status
                        .set(Status::Failed(format!("ungültige Antwort vom Worker: {e}")));
                }
            };
            match reply {
                Reply::Progress(p) => kb.status.set(Status::Loading(p)),
                Reply::Ready {
                    manifest,
                    tables,
                    ms,
                } => {
                    kb.tables.set(tables.clone());
                    kb.status.set(Status::Ready {
                        manifest,
                        tables,
                        ms,
                    });
                }
                Reply::Failed { error } => kb.status.set(Status::Failed(error)),
                Reply::Result { id, result } => {
                    if let Some(tx) =
                        INNER.with(|i| i.borrow_mut().as_mut().and_then(|i| i.pending.remove(&id)))
                    {
                        let _ = tx.send(result);
                    }
                }
            }
        });
        worker.set_onmessage(Some(onmessage.as_ref().unchecked_ref()));
        onmessage.forget();
        INNER.with(|i| {
            *i.borrow_mut() = Some(Inner {
                worker,
                next_id: 1,
                pending: HashMap::new(),
            })
        });
    }

    pub async fn query(&self, q: String) -> QueryResult {
        self.ensure_started();
        let rx = INNER.with(|i| {
            let mut i = i.borrow_mut();
            let inner = i.as_mut()?;
            let id = inner.next_id;
            inner.next_id += 1;
            let (tx, rx) = oneshot::channel();
            inner.pending.insert(id, tx);
            let msg = serde_json::to_string(&Request { id, query: q }).ok()?;
            inner.worker.post_message(&JsValue::from_str(&msg)).ok()?;
            Some(rx)
        });
        match rx {
            Some(rx) => rx
                .await
                .unwrap_or_else(|_| QueryResult::failed("der Worker wurde beendet")),
            None => QueryResult::failed("der Worker läuft nicht"),
        }
    }
}
