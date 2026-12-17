# Security policy

## Report privately

Use [Report a vulnerability](https://github.com/wuyangmiemiecheng-hue/enargeia-studio/security/advisories/new) on GitHub. If the form is unavailable, open a minimal issue asking the maintainer to enable a private contact channel. Do not include the affected feature, reproduction steps, attachments or sensitive details in that issue.

In the private report include the release or commit, operating system, relevant integration versions, impact, prerequisites and a minimal reproduction using synthetic data. Remove tokens, session identifiers, account information, absolute paths and client media. Never send credentials, an entire support bundle or a production project.

The maintainer will review the report privately, try to reproduce it with an isolated project and coordinate a fix and disclosure with the reporter. No fixed response time or bounty is promised.

## Supported line

| Channel | Handling |
|---|---|
| Latest published 1.x release | Primary target for security fixes |
| Development snapshots and historical R-series builds | Reports welcome. Reproduction on the current release may be requested. |

## Trust boundaries

- Open projects, add-ons and external tools only from sources you trust. Start from a copy and keep the application and linked assets backed up together.
- The desktop app coordinates local processes. Agent requests can include selected images, text, object data and camera context. The Codex discussion mode can still send data to the service. See [data handling](docs/data-handling.md).
- Review the requested scope before accepting edits. A stop request may arrive after an existing write completes. Check the scene before retrying.
- The [default update channel](docs/windows-updates.md) checks metadata on request. Report unexpected redirects, unsolicited downloads or commands through the private channel above.
- Verify installer files against their release checksums and inspect the Windows signature status. A digest alone does not authenticate the publisher. Do not disable operating-system protections.
- If a credential was shared accidentally, revoke it using the provider's controls, then report the exposure privately without repeating the secret.
