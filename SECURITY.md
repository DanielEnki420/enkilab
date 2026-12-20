# Security policy

**Deutsch** · Sicherheitsprobleme mit enkilab.eu oder diesem Repository bitte nicht in öffentlichen Issues melden. Am besten nutzt du die [private Schwachstellenmeldung von GitHub](https://github.com/DanielEnki420/enkilab/security/advisories/new) (Anmeldung bei GitHub nötig). Ohne GitHub-Konto erreichst du mich über die Kontaktangaben im [Impressum](https://enkilab.eu/impressum/). Ich bestätige den Eingang in der Regel innerhalb von sieben Tagen.

**English** · Please do not report security issues with enkilab.eu or this repository in public issues. The preferred channel is [GitHub private vulnerability reporting](https://github.com/DanielEnki420/enkilab/security/advisories/new) (requires a GitHub account). Without an account, contact me through the details in the [legal notice](https://enkilab.eu/en/imprint/). I usually acknowledge reports within seven days.

## Scope

- The static website at https://enkilab.eu/ and its build, check and publishing workflow in this repository.
- Linked projects have their own repositories and policies. OLIVERA and other external sites are out of scope.

## security.txt

The site publishes [`/.well-known/security.txt`](https://enkilab.eu/.well-known/security.txt) as defined by RFC 9116, plus an identical copy at [`/security.txt`](https://enkilab.eu/security.txt) for legacy clients. When you renew it, change `public/security.txt` and `public/.well-known/security.txt` together; the checks reject copies that differ. Its `Expires` date must be renewed before it lapses: the build check rejects an expired file or one dated more than a year ahead, and the live check reports `down` from 30 days before expiry.
