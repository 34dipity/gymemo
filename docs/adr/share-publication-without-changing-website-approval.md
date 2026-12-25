---
date: 2026-12-25
status: proposed
---

# Share publication without changing website approval

## Context

[Candidate verification](verify-candidates-before-signing-and-delivery.md) requires an attested website and approval before publication.
An archive of the pages leaves the Worker configuration outside the attestation.

## Decision

Attest the pages, dependency inventory, and Worker configuration together.
Call the [shared publisher](https://github.com/34dipity/worker-sites) at a fixed commit after manual dispatch.
Keep environment approval and [OpenID Connect](https://docs.github.com/en/actions/how-tos/secure-your-work/security-harden-deployments/oidc-with-reusable-workflows) in the calling repository.
Let Terraform manage the domain.

## Alternatives

A local publication job avoids a shared dependency but duplicates credential handling and archive validation.

## Consequences

The publisher must recognize the calling workflow.
Review changes to its source and identity requirements before updating the pin.

## Confirmation

Verify that the attestation names the calling commit before fetching credentials.
Require a dry run and check localized pages after an approved deployment.
Reconsider sharing if the identity provider requires an incompatible workflow claim.
