# Simul8:Mail - Business Requirements & Functionality

> Audience: product owners, business analysts, and anyone evaluating what
> Simul8:Mail **does for the business**. For architecture read `README.md`;
> for wire-level detail read `DESIGN.md`.

## 1. Business Purpose

- Deliver mail through a simulated SMTP relay without a live mail provider.
- Receive platform webhooks at a simulated subscriber without a public endpoint.
- Exercise a provider's failure behaviour (declined, rate-limited, unavailable)
  deterministically.

## 2. Business Scope (What the Service Provides)

| Capability | What it does |
|---|---|
| HTTP SMTP relay gateway | Accepts the `smtp_relay` JSON contract and records the message |
| Signed webhook receiver | Verifies the platform HMAC signature and records the delivery |
| Scripted outcomes | Refuses a recipient with a chosen status to test the retry taxonomy |

### What the service does NOT own

| Concern | Owner |
|---|---|
| Message content and channel selection | Sentin8:Post |
| Webhook outbox, signing, retry | Sentin8:Auth |
| Mail transport | email8:mta |

## 3. Business Capabilities

| Area | Business rule |
|---|---|
| Signature check | A webhook without a matching signature is refused (401) |
| Provider fidelity | The relay's failure status follows the adapter's taxonomy |
| Recording | Every interaction is recorded and journaled |

## 4. Business Events (Outbound)

| Event | When it fires |
|---|---|
| `simul8:mail:message:accepted` | A relay message is accepted |
| `simul8:mail:webhook:received` | A signed webhook is received |

## 5. Business Rules & Invariants

1. A webhook with a bad signature is refused.
2. Every interaction is recorded.
3. A scripted refusal is deterministic.

## 6. Target-User Roles & Use Cases

| Persona | What they do with Simul8:Mail |
|---|---|
| Developer | Points a `post.gateways` `smtp_relay` row at the simulator |
| Developer | Registers a webhook endpoint pointing at the simulator |
| QA | Injects a refusal to test the adapter's retry class |

## 7. KPIs / Success Criteria

| KPI | Target |
|---|---|
| Signature fidelity | A signed delivery verifies; an unsigned/tampered one is refused |
| Determinism | The same scripted outcome always produces the same status |

## 8. Dependencies & Reliance on Other Services

Sentin8:Auth (identity), Shield (authorization), Sentin8:Bus (events),
Sentin8:Sys (audit).

## 9. Acceptance Criteria

1. `sentin8:post`'s `smtp_relay` adapter receives its expected status shape.
2. A signed `sentin8:auth` webhook is accepted; a tampered one is refused.
3. Every interaction is recorded.

## 10. Open Business Questions

- Foreign MX/SMTP peer and DNS/DNSBL scenarios.
