//! Der Datensatz, den die Oberfläche benutzt: Personen samt ihrer Bewertung aus Runde 1.
//! Die Achsen sind `lr` (links … rechts), `la` (liberal … autoritär) und `ki`
//! (kollektivistisch … individualistisch), jeweils −2 … +2; `None` heißt „nicht belegbar“,
//! ausdrücklich nicht 0.

use std::collections::HashMap;

use serde::Serialize;
use serde_json::Value;

use crate::kb::QueryResult;

/// Zwei Abfragen in einem Rutsch: alle Personen und alle Bewertungen der ersten Runde.
pub const LOAD_QUERY: &str =
    "SELECT * FROM person ORDER BY name;\nSELECT * FROM assessment WHERE round = \"web_r1\";";

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Person {
    pub id: String,
    pub key: String,
    pub name: String,
    pub identity: String,
    pub affiliation: String,
    pub status: String,
    pub confidence: String,
    pub identity_uncertain: bool,
    pub lr: Option<i64>,
    pub ki: Option<i64>,
    pub la: Option<i64>,
    pub evidence: String,
    pub note: String,
    pub sources: Vec<String>,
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

    /// Suchtext über alle Felder, die in der Oberfläche vorkommen.
    pub fn haystack(&self) -> String {
        format!(
            "{} {} {} {} {} {}",
            self.name, self.identity, self.affiliation, self.evidence, self.note, self.status
        )
        .to_lowercase()
    }
}

pub fn parse_people(res: &QueryResult) -> Result<Vec<Person>, String> {
    if let Some(e) = res.error.as_deref() {
        return Err(e.to_string());
    }
    for s in &res.statements {
        if let Some(e) = s.error.as_deref() {
            return Err(e.to_string());
        }
    }
    let people = res
        .statements
        .first()
        .and_then(|s| s.result.as_array())
        .cloned()
        .ok_or_else(|| "unerwartetes Ergebnis für die Personenabfrage".to_string())?;
    let assessments = res
        .statements
        .get(1)
        .and_then(|s| s.result.as_array())
        .cloned()
        .unwrap_or_default();

    let mut by_person: HashMap<String, &Value> = HashMap::new();
    for a in &assessments {
        if let Some(pid) = link_id(a.get("person")) {
            by_person.insert(pid, a);
        }
    }

    let out = people
        .iter()
        .map(|p| {
            let id = p
                .get("id")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string();
            let a = by_person.get(&id).copied();
            let field = |k: &str| -> String {
                a.and_then(|a| a.get(k))
                    .and_then(Value::as_str)
                    .or_else(|| p.get(k).and_then(Value::as_str))
                    .unwrap_or_default()
                    .to_string()
            };
            let flag = |k: &str| -> bool {
                a.and_then(|a| a.get(k))
                    .and_then(Value::as_bool)
                    .or_else(|| p.get(k).and_then(Value::as_bool))
                    .unwrap_or(false)
            };
            let axis = |k: &str| -> Option<i64> {
                a.and_then(|a| a.get(k))
                    .and_then(Value::as_i64)
                    .or_else(|| p.get(k).and_then(Value::as_i64))
            };
            let sources = a
                .and_then(|a| a.get("sources"))
                .and_then(Value::as_array)
                .map(|xs| {
                    xs.iter()
                        .filter_map(Value::as_str)
                        .map(String::from)
                        .collect()
                })
                .unwrap_or_default();
            Person {
                id: id.clone(),
                key: id
                    .split_once(':')
                    .map_or(id.clone(), |(_, k)| k.to_string()),
                name: field("name"),
                identity: field("identity"),
                affiliation: field("affiliation"),
                status: field("status"),
                confidence: field("confidence"),
                identity_uncertain: flag("identity_uncertain"),
                lr: axis("lr"),
                ki: axis("ki"),
                la: axis("la"),
                evidence: field("evidence"),
                note: field("note"),
                sources,
            }
        })
        .collect();
    Ok(out)
}

/// Ein Record-Link kann als String (`"person:key"`) oder als `{id: …}` ankommen.
fn link_id(v: Option<&Value>) -> Option<String> {
    match v? {
        Value::String(s) => Some(s.clone()),
        Value::Object(o) => o.get("id").and_then(Value::as_str).map(String::from),
        _ => None,
    }
}

/// Abfrage für eine Personenseite (nur Schlüssel aus `[A-Za-z0-9_]`, siehe Router).
pub fn person_query(key: &str) -> String {
    format!(
        "SELECT * FROM person:`{key}`;\nSELECT * FROM assessment WHERE person = person:`{key}` AND round = \"web_r1\";"
    )
}

/// Ordnet die Bewertung einer einzelnen Person zur Anzeige zu.
pub fn parse_one(res: &QueryResult, key: &str) -> Result<Person, String> {
    let mut people = parse_people(res)?;
    people
        .pop()
        .filter(|p| p.key == key)
        .ok_or_else(|| format!("Person `{key}` nicht gefunden"))
}

pub fn axis_word(axis: &str, v: i64) -> &'static str {
    match (axis, v) {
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

pub fn signed(v: i64) -> String {
    if v > 0 {
        format!("+{v}")
    } else if v < 0 {
        format!("−{}", -v)
    } else {
        "0".to_string()
    }
}
