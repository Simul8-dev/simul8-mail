// SPDX-FileCopyrightText: Copyright Logically Magic Inc. <hello@logicallymagic.com>
// SPDX-FileCopyrightText: Copyright Hamid Jahanzad <Hamid@Jahanzad.com>
// SPDX-FileCopyrightText: Copyright Contributors to the Simul8:Mail
// SPDX-License-Identifier: Apache-2.0

//! # Simul8:Mail - the HTTP SMTP relay gateway and signed webhook receiver
//!
//! Owns the outside-world protocols of COMM-4 and COMM-10 (design of record
//! §2.1):
//!
//! - **COMM-4**: the generic HTTP `smtp_relay` gateway contract `sentin8:post`
//!   already has (`POST {gateway_url}` with `{to, subject, text, message_id}`,
//!   optional bearer auth, the `classify_status` failure taxonomy).
//! - **COMM-10**: a signed webhook subscriber the platform delivers to
//!   (`x-sentin8-signature: sha256=<hex>` over the raw body, `x-sentin8-event`).
//!
//! Design reference: `simul8/DESIGN.md` and
//! `../design/sentin8-simul8-simulators-design.md` §2.1, §4.

#![deny(missing_docs)]
#![forbid(unsafe_code)]

/// HTTP handlers: the management helpers and simulator endpoints.
pub mod handlers;
/// OpenAPI spec assembly.
pub mod openapi;
/// Service self-registration declarations.
pub mod registration;
/// The HTTP SMTP relay gateway (COMM-4).
pub mod relay;
/// Axum state construction and the router.
pub mod server;
/// The signed webhook receiver (COMM-10).
pub mod webhook;
