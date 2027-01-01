//! Firebase Authentication through its REST API (the JavaScript SDK is for web pages).

use crate::logic::friendly_error;
use serde_json::{json, Value};
use std::time::Duration;

// Configure this at runtime with the RISEUP_FIREBASE_API_KEY environment variable.
fn api_key() -> Result<String, AuthError> {
    std::env::var("RISEUP_FIREBASE_API_KEY")
        .ok()
        .filter(|key| !key.trim().is_empty())
        .ok_or(AuthError::Offline)
}
const ACCOUNTS: &str = "https://identitytoolkit.googleapis.com";

#[derive(Clone)]
pub struct Session {
    pub uid: String,
    pub email: String,
    pub refresh_token: String,
    /// Short-lived proof of sign-in. Empty until fetched.
    pub id_token: String,
}

pub struct Info {
    pub email_verified: bool,
}

pub enum AuthError {
    /// Firebase answered and said no.
    Rejected(String),
    /// Firebase could not be reached.
    Offline,
}

impl AuthError {
    pub fn message(&self) -> String {
        match self {
            AuthError::Rejected(code) => friendly_error(code),
            AuthError::Offline => "Cannot reach Firebase. Check your internet.".into(),
        }
    }
}

/// One HTTPS request that sends and receives JSON (also used for Firestore).
pub fn request(
    method: &str,
    url: &str,
    token: Option<&str>,
    content_type: &str,
    body: &str,
) -> Result<Value, AuthError> {
    let mut req = ureq::request(method, url)
        .timeout(Duration::from_secs(15))
        .set("Content-Type", content_type);
    if let Some(t) = token {
        req = req.set("Authorization", &format!("Bearer {t}"));
    }
    let result = if body.is_empty() { req.call() } else { req.send_string(body) };
    match result {
        Ok(response) => {
            let text = response.into_string().map_err(|_| AuthError::Offline)?;
            serde_json::from_str(&text).map_err(|_| AuthError::Offline)
        }
        Err(ureq::Error::Status(status, response)) if status < 500 => {
            let text = response.into_string().unwrap_or_default();
            let value: Value = serde_json::from_str(&text).unwrap_or_default();
            // Firestore's query endpoint wraps its error in a list.
            let error = if value.is_array() { &value[0]["error"] } else { &value["error"] };
            let code = error["message"].as_str().unwrap_or("UNKNOWN");
            Err(AuthError::Rejected(code.to_string()))
        }
        Err(_) => Err(AuthError::Offline),
    }
}

/// `path` is for example "v1/accounts:signUp".
fn call(path: &str, body: Value) -> Result<Value, AuthError> {
    let key = api_key()?;
    let url = format!("{ACCOUNTS}/{path}?key={key}");
    request("POST", &url, None, "application/json", &body.to_string())
}

fn field(value: &Value, name: &str) -> Result<String, AuthError> {
    value[name].as_str().map(str::to_string).ok_or(AuthError::Offline)
}

pub fn sign_in(email: &str, password: &str, new_account: bool) -> Result<Session, AuthError> {
    let action = if new_account { "v1/accounts:signUp" } else { "v1/accounts:signInWithPassword" };
    let v = call(action, json!({ "email": email, "password": password, "returnSecureToken": true }))?;
    if v["mfaPendingCredential"].is_string() {
        return Err(AuthError::Rejected("MFA_STILL_ON".into()));
    }
    Ok(Session {
        uid: field(&v, "localId")?,
        email: email.to_string(),
        refresh_token: field(&v, "refreshToken")?,
        id_token: field(&v, "idToken")?,
    })
}

pub fn reset_password(email: &str) -> Result<(), AuthError> {
    call("v1/accounts:sendOobCode", json!({ "requestType": "PASSWORD_RESET", "email": email })).map(|_| ())
}

/// Gets a fresh ID token for a saved sign-in.
pub fn refresh(mut session: Session) -> Result<Session, AuthError> {
    let key = api_key()?;
    let url = format!("https://securetoken.googleapis.com/v1/token?key={key}");
    let body = format!("grant_type=refresh_token&refresh_token={}", session.refresh_token);
    let v = request("POST", &url, None, "application/x-www-form-urlencoded", &body)?;
    session.refresh_token = field(&v, "refresh_token")?;
    session.id_token = field(&v, "id_token")?;
    Ok(session)
}

pub fn info(session: &Session) -> Result<Info, AuthError> {
    let v = call("v1/accounts:lookup", json!({ "idToken": session.id_token }))?;
    let user = &v["users"][0];
    Ok(Info {
        email_verified: user["emailVerified"].as_bool().unwrap_or(false),
    })
}

pub fn send_verification(session: &Session) -> Result<(), AuthError> {
    call("v1/accounts:sendOobCode", json!({ "requestType": "VERIFY_EMAIL", "idToken": session.id_token }))
        .map(|_| ())
}

/// Accepts the whole link from the reset email, or just its code.
pub fn code_from(input: &str) -> String {
    let text = input.trim();
    let code = text.split_once("oobCode=").map_or(text, |(_, rest)| rest);
    code.split('&').next().unwrap_or("").to_string()
}

/// Firebase checks the emailed code, and that it belongs to this account, before the change.
pub fn apply_reset(email: &str, code: &str, new_password: &str) -> Result<(), AuthError> {
    let v = call("v1/accounts:resetPassword", json!({ "oobCode": code }))?;
    if !v["email"].as_str().is_some_and(|e| e.eq_ignore_ascii_case(email)) {
        return Err(AuthError::Rejected("INVALID_OOB_CODE".into()));
    }
    call("v1/accounts:resetPassword", json!({ "oobCode": code, "newPassword": new_password })).map(|_| ())
}

pub fn delete_account(session: &Session) -> Result<(), AuthError> {
    call("v1/accounts:delete", json!({ "idToken": session.id_token })).map(|_| ())
}

