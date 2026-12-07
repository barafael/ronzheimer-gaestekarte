//! Gemeinsame Bausteine: Ergebnisdarstellung mit Personen-Links und das SurrealQL-Highlighting
//! des Notizbuchs.

use leptos::prelude::*;
use serde_json::Value;

use crate::router::{Route, href};

// ------------------------------------------------------------------ Werte

pub fn text(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Null => String::new(),
        Value::Number(n) => n.to_string(),
        Value::Bool(b) => b.to_string(),
        other => other.to_string(),
    }
}

// ------------------------------------------------------------------ Links und Ergebnisse

fn person_key(rid: &str) -> Option<&str> {
    rid.strip_prefix("person:")
        .filter(|k| crate::router::valid_key(k))
}

fn rid_link(rid: &str, label: Option<String>) -> AnyView {
    match person_key(rid) {
        Some(k) => {
            let h = href(&Route::Person(k.to_string()));
            view! { <a class="rid" href=h title=rid.to_string()>{label.unwrap_or_else(|| rid.to_string())}</a> }
                .into_any()
        }
        None => label.unwrap_or_else(|| rid.to_string()).into_any(),
    }
}

const LABEL_FIELDS: [&str; 4] = ["name", "title", "label", "text"];

fn label_of(v: &Value) -> Option<String> {
    let o = v.as_object()?;
    LABEL_FIELDS
        .iter()
        .find_map(|k| o.get(*k)?.as_str().map(String::from))
}

/// Jedes Abfrageergebnis: Tabellen (Arrays von Objekten), Chips (Arrays von Skalaren) oder
/// Schlüssel/Wert-Listen. Personen-IDs werden zu Links.
pub fn value_view(v: &Value) -> AnyView {
    match v {
        Value::Null => view! { <span class="null">"NONE"</span> }.into_any(),
        Value::Bool(b) => view! {
            <span class=if *b { "bool yes" } else { "bool no" }>{if *b { "true" } else { "false" }}</span>
        }
        .into_any(),
        Value::Number(n) => view! { <span class="num">{n.to_string()}</span> }.into_any(),
        Value::String(s) => match person_key(s) {
            Some(k) => {
                let h = href(&Route::Person(k.to_string()));
                view! { <a class="rid" href=h>{s.clone()}</a> }.into_any()
            }
            None => view! { <span class="str">{s.clone()}</span> }.into_any(),
        },
        Value::Array(a) if a.is_empty() => view! { <span class="null">"[ ]"</span> }.into_any(),
        Value::Array(a) if a.iter().all(|x| !x.is_object() && !x.is_array()) => view! {
            <span class="chips">
                {a.iter().map(|x| view! { <span class="chip">{value_view(x)}</span> }).collect_view()}
            </span>
        }
        .into_any(),
        Value::Array(a)
            if a.iter().all(|x| {
                x.as_object().is_some_and(|o| o.len() == 2 && o.contains_key("id"))
                    && label_of(x).is_some()
            }) =>
        {
            view! {
                <span class="chips">
                    {a.iter().map(|x| view! {
                        <span class="chip">{rid_link(&text(&x["id"]), label_of(x))}</span>
                    }).collect_view()}
                </span>
            }
            .into_any()
        }
        Value::Array(a) if a.iter().all(|x| x.is_object()) => {
            let mut cols: Vec<String> = vec![];
            for row in a {
                for k in row.as_object().into_iter().flat_map(|o| o.keys()) {
                    if !cols.contains(k) {
                        cols.push(k.clone());
                    }
                }
            }
            if cols.len() > 9 || cols.is_empty() {
                return view! {
                    <ol class="rows">
                        {a.iter().map(|x| view! { <li>{value_view(x)}</li> }).collect_view()}
                    </ol>
                }
                .into_any();
            }
            let head = cols.clone();
            view! {
                <div class="table-wrap">
                    <table class="result">
                        <thead>
                            <tr>{head.into_iter().map(|c| view! { <th>{c}</th> }).collect_view()}</tr>
                        </thead>
                        <tbody>
                            {a.iter().map(|row| {
                                let cells = cols.iter().map(|c| row.get(c).cloned().unwrap_or(Value::Null)).collect::<Vec<_>>();
                                view! {
                                    <tr>{cells.iter().map(|x| view! { <td>{value_view(x)}</td> }).collect_view()}</tr>
                                }
                            }).collect_view()}
                        </tbody>
                    </table>
                </div>
            }
            .into_any()
        }
        Value::Array(a) => view! {
            <ol class="rows">
                {a.iter().map(|x| view! { <li>{value_view(x)}</li> }).collect_view()}
            </ol>
        }
        .into_any(),
        Value::Object(o) => {
            if let (Some(Value::String(id)), Some(label)) = (o.get("id"), label_of(v)) {
                if o.len() == 2 {
                    return rid_link(id, Some(label));
                }
            }
            view! {
                <dl class="obj">
                    {o.iter().map(|(k, x)| view! { <dt>{k.clone()}</dt><dd>{value_view(x)}</dd> }).collect_view()}
                </dl>
            }
            .into_any()
        }
    }
}

// ------------------------------------------------------------------ SurrealQL-Highlighting

const KEYWORDS: &[&str] = &[
    "SELECT",
    "FROM",
    "WHERE",
    "RETURN",
    "LET",
    "IF",
    "ELSE",
    "THEN",
    "END",
    "ORDER",
    "BY",
    "GROUP",
    "ALL",
    "VALUE",
    "AND",
    "OR",
    "NOT",
    "IN",
    "CONTAINS",
    "CONTAINSANY",
    "CONTAINSALL",
    "CONTAINSNOT",
    "CONTAINSNONE",
    "INSIDE",
    "AS",
    "LIMIT",
    "START",
    "ONLY",
    "DESC",
    "ASC",
    "FOR",
    "FETCH",
    "SPLIT",
    "OMIT",
    "INFO",
    "DB",
    "TABLE",
    "COUNT",
    "CREATE",
    "UPDATE",
    "UPSERT",
    "DELETE",
    "RELATE",
    "INSERT",
    "INTO",
    "SET",
    "CONTENT",
    "MERGE",
    "DEFINE",
    "REMOVE",
    "FUNCTION",
    "FIELD",
    "INDEX",
    "TYPE",
    "RELATION",
    "BEGIN",
    "COMMIT",
    "CANCEL",
    "TRANSACTION",
    "IS",
    "OVERWRITE",
    "WITH",
];

fn sql_tokens(q: &str) -> Vec<(&'static str, String)> {
    let c: Vec<char> = q.chars().collect();
    let mut out: Vec<(&'static str, String)> = vec![];
    let mut push = |cls: &'static str, t: String| match out.last_mut() {
        Some((c0, t0)) if *c0 == cls && cls.is_empty() => t0.push_str(&t),
        _ => out.push((cls, t)),
    };
    let word = |ch: char| ch.is_alphanumeric() || ch == '_';
    let mut i = 0;
    while i < c.len() {
        let ch = c[i];
        let rest = |n: usize| c[i..(i + n).min(c.len())].iter().collect::<String>();
        if rest(2) == "--" || rest(2) == "//" {
            let j = c[i..]
                .iter()
                .position(|&x| x == '\n')
                .map_or(c.len(), |p| i + p);
            push("c", c[i..j].iter().collect());
            i = j;
        } else if ch == '"' || ch == '\'' {
            let mut j = i + 1;
            while j < c.len() && c[j] != ch {
                j += if c[j] == '\\' { 2 } else { 1 };
            }
            let j = (j + 1).min(c.len());
            push("s", c[i..j].iter().collect());
            i = j;
        } else if ch == '$' {
            let mut j = i + 1;
            while j < c.len() && word(c[j]) {
                j += 1;
            }
            push("p", c[i..j].iter().collect());
            i = j;
        } else if rest(2) == "->" || rest(2) == "<-" {
            push("a", rest(2));
            i += 2;
        } else if ch.is_ascii_digit() {
            let mut j = i;
            while j < c.len()
                && (c[j].is_ascii_digit() || c[j] == '.')
                && !(c[j] == '.' && c.get(j + 1) == Some(&'.'))
            {
                j += 1;
            }
            push("n", c[i..j].iter().collect());
            i = j;
        } else if word(ch) {
            let mut j = i;
            while j < c.len() && word(c[j]) {
                j += 1;
            }
            if c.get(j) == Some(&':') && c.get(j + 1) == Some(&':') {
                while c.get(j) == Some(&':') && c.get(j + 1) == Some(&':') {
                    j += 2;
                    while j < c.len() && word(c[j]) {
                        j += 1;
                    }
                }
                push("f", c[i..j].iter().collect());
            } else if c.get(j) == Some(&':')
                && c.get(j + 1)
                    .is_some_and(|&x| word(x) || x == '`' || x == '⟨')
            {
                let mut k = j + 1;
                match c[k] {
                    '`' | '⟨' => {
                        let close = if c[k] == '`' { '`' } else { '⟩' };
                        k += 1;
                        while k < c.len() && c[k] != close {
                            k += 1;
                        }
                        k = (k + 1).min(c.len());
                    }
                    _ => {
                        while k < c.len() && word(c[k]) {
                            k += 1;
                        }
                    }
                }
                push("r", c[i..k].iter().collect());
                j = k;
            } else {
                let w: String = c[i..j].iter().collect();
                let upper = w.to_uppercase();
                let cls = if KEYWORDS.contains(&upper.as_str()) {
                    "k"
                } else if matches!(
                    w.as_str(),
                    "true" | "false" | "True" | "False" | "NONE" | "NULL"
                ) {
                    "l"
                } else {
                    ""
                };
                push(cls, w);
            }
            i = j;
        } else {
            push("", ch.to_string());
            i += 1;
        }
    }
    out
}

pub fn highlight(q: &str) -> Vec<AnyView> {
    sql_tokens(q)
        .into_iter()
        .map(|(cls, t)| {
            if cls.is_empty() {
                t.into_any()
            } else {
                view! { <span class=format!("t-{cls}")>{t}</span> }.into_any()
            }
        })
        .collect()
}
