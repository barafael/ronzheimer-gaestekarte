//! Der Datensatz für Karte & Dossiers (`data/viewer.json`, sofort geladen ohne SurrealDB-WASM):
//! Personen samt ihrer Runde-3-Bewertung (kontinuierliche Float-Achsen −2.0 … +2.0) und Stances.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Stance {
    pub topic: String,
    pub axis: Option<String>,
    pub value: Option<f64>,
    pub position: String,
    pub quote: Option<String>,
    pub date: Option<String>,
    pub source: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Person {
    pub id: String,
    pub key: String,
    pub name: String,
    pub identity: String,
    pub affiliation: String,
    pub status: String,
    pub confidence: String,
    pub identity_uncertain: bool,
    pub lr: Option<f64>,
    pub ki: Option<f64>,
    pub la: Option<f64>,
    pub evidence: String,
    pub note: String,
    pub sources: Vec<String>,
    pub stances: Vec<Stance>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ViewerBundle {
    pub tables: BTreeMap<String, u64>,
    pub people: Vec<Person>,
}

impl Person {
    pub fn complete(&self) -> bool {
        self.lr.is_some() && self.ki.is_some() && self.la.is_some()
    }

    pub fn conf_label(&self) -> &'static str {
        match self.confidence.as_str() {
            "hoch" => "hoch",
            "mittel" => "mittel",
            "niedrig" => "niedrig",
            _ => "ohne",
        }
    }

    pub fn status_label(&self) -> &'static str {
        match self.status.as_str() {
            "eingeordnet" => "eingeordnet",
            "teilweise" => "teilweise",
            _ => "nicht eingeordnet",
        }
    }

    /// Suchtext über alle Felder, die in der Oberfläche vorkommen (inkl. Stances).
    pub fn haystack(&self) -> String {
        let mut s = format!(
            "{} {} {} {} {} {}",
            self.name, self.identity, self.affiliation, self.evidence, self.note, self.status
        );
        for st in &self.stances {
            s.push(' ');
            s.push_str(topic_label(&st.topic));
            s.push(' ');
            s.push_str(&st.position);
        }
        s.to_lowercase()
    }
}

pub async fn fetch_bundle(file: &str, build: &str) -> Result<ViewerBundle, String> {
    let win = web_sys::window().ok_or_else(|| "kein Browser-Fenster".to_string())?;
    let url = format!("./data/{file}?v={build}");
    let text = rzcore::web::response_text(win.fetch_with_str(&url), file).await?;
    serde_json::from_str(&text).map_err(|e| format!("{file}: {e}"))
}

pub async fn fetch_viewer_bundle(build: &str) -> Result<ViewerBundle, String> {
    fetch_bundle("viewer.json", build).await
}

pub async fn fetch_ungeskriptet_bundle(build: &str) -> Result<ViewerBundle, String> {
    fetch_bundle("ungeskriptet.json", build).await
}

pub fn topic_label(topic: &str) -> &'static str {
    match topic {
        "ukraine_russland" => "Ukraine & Russland",
        "usa_trump" => "USA & Trump",
        "nato_bundeswehr" => "NATO & Bundeswehr",
        "israel_nahost" => "Israel & Nahost",
        "china" => "China",
        "eu_integration" => "EU & Europa",
        "migration" => "Migration",
        "innere_sicherheit" => "Innere Sicherheit",
        "buergerrechte" => "Bürgerrechte",
        "sozialstaat" => "Sozialstaat",
        "steuern_finanzen" => "Steuern & Finanzen",
        "wirtschaft_markt" => "Wirtschaft & Markt",
        "klima_energie" => "Klima & Energie",
        "gesellschaft_identitaet" => "Gesellschaft",
        "afd_brandmauer" => "AfD & Brandmauer",
        _ => "Sonstiges",
    }
}

pub fn axis_short(axis: &str) -> &'static str {
    match axis {
        "lr" => "L–R",
        "la" => "L–A",
        "ki" => "K–I",
        _ => "",
    }
}

pub fn axis_word(axis: &str, v: f64) -> &'static str {
    let bucket = if v <= -1.4 {
        -2
    } else if v <= -0.35 {
        -1
    } else if v < 0.35 {
        0
    } else if v < 1.4 {
        1
    } else {
        2
    };
    match (axis, bucket) {
        ("lr", -2) => "links",
        ("lr", -1) => "eher links",
        ("lr", 0) => "Mitte",
        ("lr", 1) => "eher rechts",
        ("lr", _) => "rechts",
        ("la", -2) => "liberal",
        ("la", -1) => "eher liberal",
        ("la", 0) => "Mitte",
        ("la", 1) => "eher autoritär",
        ("la", _) => "autoritär",
        ("ki", -2) => "kollektivistisch",
        ("ki", -1) => "eher kollektivistisch",
        ("ki", 0) => "Mitte",
        ("ki", 1) => "eher individualistisch",
        _ => "individualistisch",
    }
}

pub fn signed(v: f64) -> String {
    let v = if v.abs() < 0.05 { 0.0 } else { v };
    if v > 0.0 {
        format!("+{v:.1}")
    } else if v < 0.0 {
        format!("−{:.1}", -v)
    } else {
        "0.0".to_string()
    }
}
