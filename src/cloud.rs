//! The leaderboard, stored in Cloud Firestore.

use crate::auth::{request, AuthError, Session};
use serde_json::{json, Value};

const DOCS: &str = "https://firestore.googleapis.com/v1/projects/riseup-11dde/databases/(default)/documents";

pub struct Entry {
    pub uid: String,
    pub name: String,
    pub points: i64,
    pub streak: i64,
    pub pfp: String,
}

pub fn publish(s: &Session, name: &str, points: u32, streak: u32, pfp: &str) -> Result<(), AuthError> {
    // Firestore's REST format writes integers as strings.
    let mut body = json!({ "fields": {
        "name": { "stringValue": name },
        "points": { "integerValue": points.to_string() },
        "streak": { "integerValue": streak.to_string() },
    }});
    if !pfp.is_empty() {
        body["fields"]["pfp"] = json!({ "stringValue": pfp });
    }
    let url = format!("{DOCS}/leaderboard/{}", s.uid);
    request("PATCH", &url, Some(&s.id_token), "application/json", &body.to_string()).map(|_| ())
}

pub fn leave(s: &Session) -> Result<(), AuthError> {
    let url = format!("{DOCS}/leaderboard/{}", s.uid);
    request("DELETE", &url, Some(&s.id_token), "application/json", "").map(|_| ())
}

fn number(v: &Value) -> i64 {
    v["integerValue"].as_str().and_then(|x| x.parse().ok()).unwrap_or(0)
}

pub fn top(s: &Session) -> Result<Vec<Entry>, AuthError> {
    let query = json!({ "structuredQuery": {
        "from": [{ "collectionId": "leaderboard" }],
        "orderBy": [{ "field": { "fieldPath": "points" }, "direction": "DESCENDING" }],
        "limit": 50
    }});
    let url = format!("{DOCS}:runQuery");
    let v = request("POST", &url, Some(&s.id_token), "application/json", &query.to_string())?;
    let rows = v.as_array().ok_or(AuthError::Offline)?;
    Ok(rows
        .iter()
        .filter_map(|row| {
            let doc = &row["document"];
            let uid = doc["name"].as_str()?.rsplit('/').next()?.to_string();
            let f = &doc["fields"];
            Some(Entry {
                uid,
                name: f["name"]["stringValue"].as_str().unwrap_or("Someone").to_string(),
                points: number(&f["points"]),
                streak: number(&f["streak"]),
                pfp: f["pfp"]["stringValue"].as_str().unwrap_or("").to_string(),
            })
        })
        .collect())
}
