# Simul8:Mail - Detailed Design Document

> Wire-level design of the HTTP SMTP relay gateway and signed webhook receiver.
> For the overview read `README.md`; business functionality `BUSINESS.md`.
> Design of record: `../../design/sentin8-simul8-simulators-design.md` §2.1.

## 1. Scope & Context

**Owns** COMM-4 (the `smtp_relay` gateway contract) and COMM-10 (a signed
webhook subscriber). **Does NOT own** message composition (Sentin8:Post), the
webhook outbox/retry engine (Sentin8:Auth), the mail transport (`email8:mta`),
or any live traffic.

```mermaid
graph TD
    subgraph MAIL["simul8:mail (schema mail)"]
        R["relay: POST /relay"]
        W["webhook: POST /webhook"]
        MGMT["shared management (runtime)"]
    end
    POST["sentin8:post"] --> R
    AUTH["sentin8:auth"] --> W
    R --> DB[("mail.runs")]
    W --> DB
```

## 2. Runtime Architecture

Boot on `sentin8-shell`; `build_state` builds the shared
`simul8::runtime::SimulatorState` for the mail family, resolves the environment
from `SIMUL8_MAIL_ENV_ID`, and reads the webhook secret from
`SIMUL8_MAIL_WEBHOOK_SECRET`.

## 3. Data Model

Schema `mail`, database `simul8`, role `simul8_mail_service`
(`bypass_rls: false`): `simulators`, `scenarios`, `runs`, `seeds`, `outbox`,
`audit_journal` - every tenant table `ENABLE` + `FORCE ROW LEVEL SECURITY`.

## 4. API Surface

| Method | Path | Who calls it | Auth |
|---|---|---|---|
| POST | `/relay` | `sentin8:post` `smtp_relay` at the configured `gateway_url` | optional bearer |
| POST | `/webhook` | `sentin8:auth` (HMAC-signed) | `x-sentin8-signature` HMAC-SHA256 |
| POST | `/v1/relay/test` | operator console / tests | management |
| GET | `/v1/health` | fleet probe | none |
| - | `/v1/simulators`, `/v1/scenarios`, `/v1/runs`, `/v1/reset`, `/v1/admin/*` | console, Dash | `simul8:mail:simulator:{read,write}` |

## 5. Cross-Cutting Concerns

- AuthN/AuthZ via Shield; tenant + RLS; outbox; audit journal.
- Webhook signature verified in constant time over the raw bytes.

## 6. Failure Modes & Recovery

| Failure | Behaviour |
|---|---|
| Missing `to` on `/relay` | 400 |
| Scripted refusal | 400 (permanent) / 429 / 503 (retryable) |
| Bad webhook signature | 401 |
| Body not JSON | 400 |

## 7. Concurrency & Performance Model

One transaction per interaction record; the scenario cache is read per request.

## 8. Invariants, Insecure-Defaults Rejected, Unsafe Rationale

- The webhook signature is constant-time.
- No `unsafe` code.

## 9. Testing Strategy

- Unit: the HMAC signing vector and constant-time comparison.
- Integration: the relay and webhook endpoints against a live schema.
- E2E: `sentin8:post` and `sentin8:auth` against the simulator.

## 10. Open Questions

- Foreign MX/SMTP peers (COMM-6/7) and DNS/DNSBL (COMM-8) scenarios.
