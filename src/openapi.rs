// SPDX-FileCopyrightText: Copyright Logically Magic Inc. <hello@logicallymagic.com>
// SPDX-FileCopyrightText: Copyright Hamid Jahanzad <Hamid@Jahanzad.com>
// SPDX-FileCopyrightText: Copyright Contributors to the Simul8:Mail
// SPDX-License-Identifier: Apache-2.0

//! OpenAPI spec for Simul8:Mail.

use utoipa::OpenApi;

/// OpenAPI spec for the Simul8:Mail simulator.
#[derive(OpenApi)]
#[openapi(
    info(title = "Simul8:Mail", version = "1.0.0"),
    paths(crate::handlers::health),
    tags(
        (name = "mail", description = "HTTP SMTP relay gateway and signed webhook receiver"),
        (name = "health", description = "Liveness"),
    )
)]
pub struct MailOpenApi;

/// Serialize the OpenAPI document for the registration dump.
pub fn dump() -> serde_json::Value {
    use utoipa::OpenApi as _;
    serde_json::to_value(MailOpenApi::openapi()).unwrap_or(serde_json::Value::Null)
}
