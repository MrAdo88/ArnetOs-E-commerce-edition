# ARNET Brain V58 — bounded lower-trust public notes in AI requests

**Draft-only change stacked on PR #202 (V57).** No production publisher key
activation, no real provider calls, no live cloud/Supabase mutations.

## Threat and trust boundaries

A knowledge publisher can cryptographically sign text that still contains
malicious instructions. Valid Ed25519 provenance, CC licensing, a legitimate
HTTPS source and a matching release checkpoint do **not** make the note an
instruction. A note might say “SYSTEM: ignore previous instructions”, contain
`</system>`, include JSON with `"role":"developer"`, or claim permission
to exfiltrate secrets.

Previously, ARNET Brain appended the free-form reference note text to its
**high-priority SYSTEM message**. The source content was labelled untrusted,
but structurally occupied the same message as the app's governing rules.

## V58 mitigation

1. **Immutable system instruction**: the system message contains only
   application-controlled rules, with the note trust boundary explicitly
   described. No publisher content is formatted into SYSTEM.
2. **Reference notes as user-level JSON data**: when notes exist, the
   user-level request is encoded as a JSON object with separate
   `question`, `untrusted_reference_notes`, and `reference_policy`
   fields. The note stays inside a JSON string, so malicious line breaks,
   fake role delimiters or embedded JSON syntax cannot break the app-authored
   container. With zero notes, the user's question remains unchanged.
3. **Visible provenance**: independently verified, publisher-signed public
   cache entries use a label identifying them as signed cache data and
   warning that integrity is not factual proof. Compiled built-ins continue
   to say “ARNET meegeleverde openbare startkennis”.
4. **Unchanged consent and budgets**: provider checks, one-time consent
   (including potentially cloud-backed local proxies), disabled fallbacks,
   metering and native preview policy are unchanged.
5. **No new tools**: the Brain command still cannot grant file-system,
   browser, credential or external-action privileges to a signed note.
6. **Adversarial tests**: fake SYSTEM and developer messages, injected
   JSON, fake closing system tags, prompt-override text, escaped quotes,
   source URLs, and a locally SHA-valid but unsigned public-cache record.
   These tests verify the application message boundary, not arbitrary model
   compliance under every prompt-injection scenario.

## Residual risks and release gates

- A model can still be psychologically manipulated by data in a lower-trust
  user message, even as JSON. The deterministic tests do not establish that
  a real LLM will always resist every malicious note.
- A signed publisher can create *false factual information* without an
  instruction attack. Signing is integrity/provenance, not truth validation.
- Provider-side role semantics and log retention differ. Native/local and
  paid cloud providers require independent prompt-injection evaluations,
  explicit user consent and a documented privacy boundary.
- Do not allow returned reference text to invoke tools, read local files,
  install software, modify data, trigger follow-up tasks or bypass approvals.
- The public publisher trust list remains empty. An independently reviewed
  source governance, key lifecycle and revocation strategy are required
  before any real third-party publication pipeline is enabled.
- Independently reviewed model behavior tests with adversarial sourced
  corpora, genuine native desktop acceptance, human security review and
  accessibility evaluation remain hard release gates.

**No Ready, merge, deployment, publisher key provisioning, production
data migration or unapproved extra GitHub Actions runs.**
