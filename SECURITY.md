# Security policy

**Deutsch** · Sicherheitsprobleme mit enkilab.eu oder diesem Repository bitte nicht in öffentlichen Issues melden. Schreib mir über die Kontaktangaben im [Impressum](https://enkilab.eu/impressum/). Ich bestätige den Eingang in der Regel innerhalb von sieben Tagen.

**English** · Please do not report security issues with enkilab.eu or this repository in public issues. Contact me through the details in the [legal notice](https://enkilab.eu/en/imprint/). I usually acknowledge reports within seven days.

## Scope

- The static website at https://enkilab.eu/ and its build, check and publishing workflow in this repository.
- Linked projects have their own repositories and policies. OLIVERA and other external sites are out of scope.

## security.txt

The site publishes [`/security.txt`](https://enkilab.eu/security.txt). The pinned GitHub Pages upload action drops hidden directories, so the file is served at the top level that RFC 9116 permits for legacy clients, not under `/.well-known/`. Its `Expires` date must be renewed before it lapses: the build check rejects an expired file or one dated more than a year ahead, and the live check reports `down` from 30 days before expiry.
