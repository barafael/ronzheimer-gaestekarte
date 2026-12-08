//! Der Datensatz, den die Oberfläche benutzt: Personen samt ihrer Bewertung und Einzelpositionen
//! (Stances) aus Runde 2. Die Achsen sind `lr` (links … rechts), `la` (liberal … autoritär) und `ki`
//! (kollektivistisch … individualistisch), jeweils −2 … +2; `None` heißt „nicht belegbar“,
//! ausdrücklich nicht 0.

use std::collections::HashMap;

use serde::Serialize;
use serde_json::Value;

use crate::kb::QueryResult;

/// Drei Abfragen in einem Rutsch: alle Personen, alle Runde-3-Bewertungen und alle Runde-3-Stances.
pub const LOAD_QUERY: &str = "SELECT * FROM person ORDER BY name;\nSELECT * FROM assessment WHERE round = \"web_r3\";\nSELECT * FROM stance WHERE round = \"web_r3\";";

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Stance {
    pub topic: String,
    pub axis: Option<String>,
    pub value: Option<f64>,
    pub position: String,
    pub quote: Option<String>,
    pub date: Option<String>,
    pub source: Option<String>,
}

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
    pub lr: Option<f64>,
    pub ki: Option<f64>,
    pub la: Option<f64>,
    pub evidence: String,
    pub note: String,
    pub sources: Vec<String>,
    pub stances: Vec<Stance>,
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
    let raw_stances = res
        .statements
        .get(2)
        .and_then(|s| s.result.as_array())
        .cloned()
        .unwrap_or_default();

    let mut by_person: HashMap<String, &Value> = HashMap::new();
    for a in &assessments {
        if let Some(pid) = link_id(a.get("person")) {
            by_person.insert(pid, a);
        }
    }

    let mut stances_by_person: HashMap<String, Vec<Stance>> = HashMap::new();
    for st in &raw_stances {
        if let Some(pid) = link_id(st.get("person")) {
            let opt_str = |k: &str| {
                st.get(k)
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .filter(|v| !v.is_empty())
                    .map(String::from)
            };
            let Some(position) = opt_str("position") else {
                continue;
            };
            stances_by_person.entry(pid).or_default().push(Stance {
                topic: opt_str("topic").unwrap_or_else(|| "sonstiges".into()),
                axis: opt_str("axis"),
                value: st.get("value").and_then(Value::as_f64),
                position,
                quote: opt_str("quote"),
                date: opt_str("date"),
                source: opt_str("source"),
            });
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
            let axis = |k: &str| -> Option<f64> {
                a.and_then(|a| a.get(k))
                    .and_then(Value::as_f64)
                    .or_else(|| p.get(k).and_then(Value::as_f64))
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
            let mut stances = stances_by_person.remove(&id).unwrap_or_default();
            stances.sort_by(|x, y| y.date.cmp(&x.date).then_with(|| x.topic.cmp(&y.topic)));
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
                stances,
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
        "SELECT * FROM person:`{key}`;\nSELECT * FROM assessment WHERE person = person:`{key}` AND round = \"web_r3\";\nSELECT * FROM stance WHERE person = person:`{key}` AND round = \"web_r3\";"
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
