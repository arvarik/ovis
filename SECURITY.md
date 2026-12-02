# Security policy

OVIS connects directly to your Onyx Postgres database and OpenSearch index,
optionally holds an Onyx API or personal access token for connector and pruning
actions, and can hold bearer and LLM provider keys. A security bug can expose
indexed documents or trigger destructive operations, so reports receive
immediate attention.

## Supported versions

Security fixes ship on the latest release. Upgrade to it before reporting, and
let us know if the issue still reproduces there.

| Version        | Gets security fixes |
| -------------- | ------------------- |
| Latest release | Yes                 |
| Older releases | No                  |

## Report a vulnerability

Do not post vulnerability details in a public issue or pull request. Report
them privately in one of two ways:

- Email the maintainer at
  [arvind.arikatla@gmail.com](mailto:arvind.arikatla@gmail.com) with
  "OVIS security" in the subject.
- Use **Report a vulnerability** on the
  [Security tab](https://github.com/arvarik/ovis/security/advisories/new).
  GitHub keeps the report private.

Include these details in your report:

1. The OVIS version or commit (`GET /api/v1/system/version` or `ovis --version`)
   and how you run it: the GHCR container image, Docker Compose, a native
   `ovis-backend` binary, or `ovis server`.
2. Relevant configuration settings, such as `OVIS_API_TOKEN`,
   `OVIS_CORS_ORIGINS`, `OVIS_BIND` or `OVIS_HOST`, and whether a reverse proxy
   sits in front.
3. Steps to reproduce the issue and what an attacker can read or modify.

The maintainer responds to every report, coordinates a fix and disclosure
timeline, and credits you in the advisory unless you prefer to stay anonymous.

Non-sensitive hardening suggestions, such as stricter defaults or additional
validation, can be opened as a regular
[GitHub issue](https://github.com/arvarik/ovis/issues/new/choose).

## Scope

In scope: `ovis-backend`, the `ovis` CLI and TUI, the `ovis-core`,
`ovis-prune`, and `ovis-llm` crates, the embedded React web UI, the container
image (`ghcr.io/arvarik/ovis`), and the build and release pipelines.

Out of scope:

- Deployments exposed beyond localhost without `OVIS_API_TOKEN` configured and
  CORS tightened (see [Operations](docs/operations.md#security)).
- Vulnerabilities in connected external services (Onyx, Postgres, OpenSearch,
  or configured LLM and embedding providers).
- Automated scanner output without concrete reproduction steps or impact.

## Verify images and release archives

CI signs build provenance attestations for published container images and
release source archives. To verify that an image or archive came from this
repository's CI workflow, run:

```bash
gh attestation verify oci://ghcr.io/arvarik/ovis:latest --owner arvarik
gh attestation verify ovis-v1.0.3.tar.gz --owner arvarik
```
