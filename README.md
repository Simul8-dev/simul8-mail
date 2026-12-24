# Simul8:Mail

**Website: [simul8.sentin8.dev](https://simul8.sentin8.dev/)** - the product pages, the per-service design of record, and the security model.

The HTTP SMTP relay gateway and signed webhook receiver simulator (COMM-4,
COMM-10).

## 1. Summary

Simul8:Mail serves the outside-world protocols an environment needs to deliver
mail and receive webhooks without a live provider:

- the **HTTP SMTP relay gateway** `sentin8:post`'s `smtp_relay` provider
  already posts to (`POST /relay` with `{to, subject, text, message_id}`);
- a **signed webhook receiver** for the deliveries `sentin8:auth` (and
  `bill8:webhooks`) send: HMAC-SHA256 over the raw body in
  `x-sentin8-signature: sha256=<hex>` with `x-sentin8-event`.

## 2. Motivation

`sentin8:post` had a real `smtp_relay` adapter with no relay to point at, and
`sentin8:auth`'s webhook system could not be exercised without a public
subscriber endpoint. Both are outside-world concerns.

## 3. Architecture & High-Level Design

```mermaid
graph TD
    POST["sentin8:post (smtp_relay gateway row)"] -->|"POST gateway_url"| R["/relay"]
    AUTH["sentin8:auth (webhook outbox)"] -->|"HMAC-signed POST"| W["/webhook"]
    R --> RUN[("mail.runs")]
    W --> RUN
    OP["operator console / Dash"] --> MGMT["shared management surface"]
```

## 4. Key Traits and Data Structures

- **The relay contract**: `{to, subject, text, message_id}` JSON, optional
  bearer auth, and the `classify_status` failure taxonomy (2xx settles, 429
  retryable, 4xx permanent, 5xx retryable).
- **The webhook signature**: HMAC-SHA256 over the raw body keyed by the shared
  secret (`SIMUL8_MAIL_WEBHOOK_SECRET`), verified in constant time.

## 5. Rationale, Trade-offs, and Alternatives

- **Why the provider's own paths**: `sentin8:post` posts to the configured
  `gateway_url`; serving `/relay` lets the environment's provider row point at
  the simulator unchanged.
- **Why verify the signature**: a bad signature must be rejected exactly as a
  real subscriber would, so the failure class is exercised.

## 6. Internal Implementation & Invariants

- The signature check is constant-time.
- A scripted `outcomes` entry can make the relay refuse a recipient (400/429/
  503) to exercise the adapter's failure taxonomy.
- Every interaction is recorded in the run log and audit journal.

## 7. Unresolved Questions / Future Designs

- Foreign MX / SMTP peer simulation (COMM-6/7) and DNS/DNSBL (COMM-8) land as
  further scenarios in this family.

## Documentation map

`README.md`, `DESIGN.md`, `BUSINESS.md`. Design of record:
`../design/sentin8-simul8-simulators-design.md` §2.1 COMM-4, COMM-10.
