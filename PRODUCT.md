# Simul8:Mail - the SMTP relay gateway and webhook receiver

The outside-world protocols an environment needs to deliver mail and receive
webhooks without a live provider.

## What it stands in for

- **The HTTP SMTP relay gateway** that the platform's post `smtp_relay`
  provider already posts to: `POST /relay` with `{to, subject, text,
  message_id}`, answering with retryable and permanent failure classes
- **A signed webhook receiver** for the deliveries the auth service and
  billing send: HMAC-SHA256 over the raw body in
  `x-sentin8-signature: sha256=<hex>` with `x-sentin8-event`, answering the
  2xx / 4xx / 429 / timeout scenes

## How an environment adopts it

An environment points its `smtp_relay` gateway's `gateway_url` at the
simulator, or a webhook subscriber's endpoint at it. Nothing in the consuming
service changes.

## What it guarantees

A malformed signature or a stale timestamp is refused, not accepted: the
receiver verifies the same way a real webhook sender would, so a sandbox test
of signature validation exercises the real code path.

## Full documentation

- [Architecture (DDD)](design)
- [Business rules (BRD)](business)
- [Security](security)
- [Overview (repo README)](/docs/reference/mail/)
