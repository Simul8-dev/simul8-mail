// SPDX-FileCopyrightText: Copyright Logically Magic Inc. <hello@logicallymagic.com>
// SPDX-FileCopyrightText: Copyright Hamid Jahanzad <Hamid@Jahanzad.com>
// SPDX-FileCopyrightText: Copyright Contributors to the Simul8:Mail
// SPDX-License-Identifier: Apache-2.0

//! The HTTP SMTP relay gateway (COMM-4, `design/sentin8-simul8-simulators-design.md`
//! §2.1).
//!
//! `sentin8:post`'s `smtp_relay` provider posts a JSON body to the
//! `config.gateway_url` the environment configured:
//!
//! ```json
//! { "to": "...", "subject": "...", "text": "...", "message_id": "..." }
//! ```
//!
//! with an optional bearer token (`config.secret_ref`). `classify_status`
//! maps the HTTP status: 2xx settles, 429 is retryable, 4xx is permanent,
//! 5xx is retryable. This module serves exactly that contract, so an
//! environment's gateway row can point at the simulator unchanged.

use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::Json;
use serde_json::Value;

use crate::handlers::AppState;

/// `POST /relay` - the generic SMTP relay gateway contract.
///
/// The relay answers the JSON the `post` adapter expects and records the
/// message. An optional bearer token is echoed into the recorded request (the
/// simulator does not reject it: the real gateway decides, and a wrong token
/// is an operator configuration concern).
pub async fn smtp_relay(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Result<Json<Value>, (StatusCode, String)> {
    if let Some(env_id) = state.env_id {
        if let Err((status, msg)) =
            simul8::runtime::gate_protocol(&state.runtime, env_id, "smtp-relay").await
        {
            return Err((status, msg));
        }
    }

    let to = body
        .get("to")
        .and_then(|v| v.as_str())
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| {
            (
                StatusCode::BAD_REQUEST,
                "smtp relay: no recipient (to)".to_string(),
            )
        })?;
    let subject = body.get("subject").and_then(|v| v.as_str()).unwrap_or("");
    let text = body.get("text").and_then(|v| v.as_str()).unwrap_or("");
    let message_id = body
        .get("message_id")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();

    let bearer = headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .map(|h| h.starts_with("Bearer "))
        .unwrap_or(false);

    // A scripted scene can make the relay refuse a specific recipient (a
    // permanent 400 or a retryable 429/503), exercising the adapter's
    // failure taxonomy without a live provider.
    match crate::handlers::outcome_for(&state, "smtp-relay", to).await {
        Some(outcome) => {
            let status = match outcome.as_str() {
                "permanent" | "rejected" => StatusCode::BAD_REQUEST,
                "rate_limited" => StatusCode::TOO_MANY_REQUESTS,
                "unavailable" => StatusCode::SERVICE_UNAVAILABLE,
                _ => StatusCode::OK,
            };
            if status != StatusCode::OK {
                let _ = crate::handlers::record_simulated(
                    &state,
                    "smtp-relay",
                    serde_json::json!({ "to": to, "subject": subject, "text": text, "message_id": message_id }),
                    serde_json::json!({ "status": status.as_u16() }),
                    outcome.as_str(),
                )
                .await;
                return Err((
                    status,
                    format!("smtp relay scripted outcome: {outcome}"),
                ));
            }
        }
        None => {}
    }

    let run_id = crate::handlers::record_simulated(
        &state,
        "smtp-relay",
        serde_json::json!({
            "to": to,
            "subject": subject,
            "text": text,
            "message_id": message_id,
            "bearer": bearer,
        }),
        serde_json::json!({ "accepted": true, "to": to }),
        "accepted",
    )
    .await;

    Ok(Json(serde_json::json!({
        "accepted": true,
        "to": to,
        "subject": subject,
        "message_id": message_id,
        "simulated": true,
        "run_id": run_id,
    })))
}
