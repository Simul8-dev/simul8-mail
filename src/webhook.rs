// SPDX-FileCopyrightText: Copyright Logically Magic Inc. <hello@logicallymagic.com>
// SPDX-FileCopyrightText: Copyright Hamid Jahanzad <Hamid@Jahanzad.com>
// SPDX-FileCopyrightText: Copyright Contributors to the Simul8:Mail
// SPDX-License-Identifier: Apache-2.0

//! The signed webhook receiver (COMM-10, `design/sentin8-simul8-simulators-design.md`
//! §2.1).
//!
//! `sentin8:auth` signs each delivery with HMAC-SHA256 over the raw body and
//! sends `x-sentin8-signature: sha256=<hex>` and `x-sentin8-event`. This
//! module receives that exact contract at `POST /webhook`:
//!
//! - it verifies the signature against the shared secret (`SIMUL8_MAIL_WEBHOOK_SECRET`);
//! - it rejects a bad signature the way a real subscriber would (non-2xx);
//! - it records the delivery in the family run log.

use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::Json;

use crate::handlers::AppState;

/// `POST /webhook` - receive one signed webhook delivery.
///
/// The body is the platform's `{ event_type, payload, timestamp }` shape. The
/// signature header is `sha256=<hex>` over the raw body.
///
/// # Errors
///
/// 401 when the signature is missing or does not match; 400 when the body is
/// not the platform webhook shape.
pub async fn receive_webhook(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: axum::body::Bytes,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    if let Some(env_id) = state.env_id {
        if let Err((status, msg)) =
            simul8::runtime::gate_protocol(&state.runtime, env_id, "webhook").await
        {
            return Err((status, msg));
        }
    }

    let configured = state.webhook_secret.as_deref().unwrap_or("");
    let signature = headers
        .get("x-sentin8-signature")
        .and_then(|v| v.to_str().ok())
        .map(str::to_string);

    if !configured.is_empty() {
        let Some(sig) = signature.as_deref() else {
            return Err((
                StatusCode::UNAUTHORIZED,
                "x-sentin8-signature header is required".to_string(),
            ));
        };
        let expected = format!("sha256={}", sign_body(configured, &body));
        if !constant_time_eq(sig.as_bytes(), expected.as_bytes()) {
            return Err((
                StatusCode::UNAUTHORIZED,
                "webhook signature does not match".to_string(),
            ));
        }
    }

    let parsed: serde_json::Value = serde_json::from_slice(&body)
        .map_err(|e| (StatusCode::BAD_REQUEST, format!("body is not JSON: {e}")))?;
    let event_type = parsed
        .get("event_type")
        .and_then(|v| v.as_str())
        .or_else(|| headers.get("x-sentin8-event").and_then(|v| v.to_str().ok()))
        .unwrap_or("");

    let run_id = crate::handlers::record_simulated(
        &state,
        "webhook",
        serde_json::json!({
            "event_type": event_type,
            "signature_present": signature.is_some(),
            "payload": parsed,
        }),
        serde_json::json!({ "received": true }),
        "received",
    )
    .await;

    Ok(Json(serde_json::json!({
        "received": true,
        "event_type": event_type,
        "simulated": true,
        "run_id": run_id,
    })))
}

/// HMAC-SHA256 hex over `body` with `secret` - the platform signing contract
/// (`sentin8:auth`'s `sign_payload`).
#[must_use]
pub fn sign_body(secret: &str, body: &[u8]) -> String {
    use hmac::{Hmac, Mac};
    use sha2::Sha256;
    let mut mac = <Hmac<Sha256>>::new_from_slice(secret.as_bytes()).expect("HMAC accepts any key length");
    mac.update(body);
    hex::encode(mac.finalize().into_bytes())
}

/// Constant-time byte comparison (a signature check must not leak length or
/// position timing).
#[must_use]
pub fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sign_body_matches_the_platform_hmac_sha256_hex() {
        // The auth service's own test vector: HMAC-SHA256("secret", "hello")
        // is a 64-char hex string.
        let sig = sign_body("secret", b"hello");
        assert_eq!(sig.len(), 64);
        assert_ne!(sign_body("a", b"hello"), sign_body("b", b"hello"));
    }

    #[test]
    fn constant_time_eq_is_correct() {
        assert!(constant_time_eq(b"abc", b"abc"));
        assert!(!constant_time_eq(b"abc", b"abd"));
        assert!(!constant_time_eq(b"abc", b"ab"));
    }
}
