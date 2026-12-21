# Sicherheitsaudit vom 9. Dezember 2026

Geprüft wurde der lokale Arbeitsstand auf `feat/enkilab-v0.1.0`, einschließlich der Änderungen und neuen Dateien im Arbeitsbaum. Gegenstand waren die ausgelieferte Astro-Website, ihre Abhängigkeiten, der Workflow für GitHub Pages sowie der Adapter für Uptime Kuma. Die Prüfung umfasst statische Analyse und lokale Tests mit Loopback-Fixtures.

## Befunde am geprüften Ausgangsstand

1. **Hoch · Der Job mit Kuma-Secrets führt Dateien aus dem Build-Archiv aus.** Der Auftrag `quality` installiert und verwendet npm- und Rust-Abhängigkeiten. Anschließend packt er neben `dist` auch den Rust-Validator, das Monitoring-Skript und die gemeinsame Bibliothek. Der Auftrag `published` entpackt das Archiv und startet diese Programme in einem Schritt mit Zugriff auf die Produktions-Secrets. Ein kompromittierter Build könnte so die Integrität der Meldung und die Vertraulichkeit des Kuma-Tokens gefährden. Die Nachprüfung sollte den erwarteten Stand als reine Daten übernehmen und ohne Secrets laufen. Ein eigener Meldejob sollte den Ergebnisstatus aus dem Workflow übernehmen und einen vertrauenswürdig aus dem freigegebenen Commit bezogenen Adapter ausführen.
2. **Mittel · Die Freigaberegeln für GitHub Pages schützen die Kuma-Secrets nicht.** Die Betriebsdokumentation sieht Repository-Secrets vor. `production-config` und `published` referenzieren kein geschütztes Environment. Die manuelle Bedingung auf `main` begrenzt diese Workflow-Version, die Repository-Secrets selbst werden dadurch jedoch nicht an diese Jobs gebunden. Die Kuma-Secrets sollten in einem eigenen, auf `main` begrenzten Environment liegen. Dort lassen sich abhängig vom GitHub-Plan weitere Freigaberegeln konfigurieren. [Vorgesehene Konfiguration](architecture.md#freigabe-und-nachprüfung) · [GitHub-Dokumentation zu Environments](https://docs.github.com/en/actions/how-tos/deploy/configure-and-manage-deployments/manage-environments)
3. **Mittel · Fehler bei der Vorbereitung der Nachprüfung erreichen Kuma nicht.** Scheitert nach erfolgreichem Deployment der Download oder das Entpacken, läuft der Meldeschritt nicht. Der Actions-Lauf kann rot sein, während Kuma den zuletzt gemeldeten Zustand hält. Der getrennte Meldejob sollte nach einem erfolgreichen Deployment auch dann einen Fehler melden, wenn die Nachprüfung scheitert oder übersprungen wird.

Der hinzugezogene Advisor bestätigte diese drei Befunde unabhängig anhand des Workflows. Es gibt keinen Beleg dafür, dass ein Token abgeflossen ist. Die Befunde beschreiben die vorgesehenen Produktionspfade und ihre Vertrauensgrenzen.

## Ausgeführte Prüfungen

- Das vollständige Pflichtgate bestand, einschließlich Formatierung, Clippy, drei Rust-Tests, Astro Check, Produktionsbuild und funktionaler Monitoring-Gegenproben mit simulierten Zustellfehlern.
- OSV fand in den beiden Lockdateien keine bekannten Schwachstellen. Die npm-Ausgabe meldete ebenfalls null bekannte Schwachstellen. Gitleaks meldete für lokale Git-Historie, Projektdateien und `dist` keine Treffer.
- Actionlint akzeptierte den GitHub-Workflow. ShellCheck akzeptierte die eigenen Shell-Skripte. Die übernommenen Dateien stimmten byteweise mit dem gepinnten Correctness-Checks-Checkout überein.
- In den drei erzeugten HTML-Dateien fand die statische Prüfung keine eingebetteten Skripte, Iframes, Inline-Eventhandler, Formulare oder extern geladenen Bild- und Stylesheet-Ressourcen.

## Prüfgrenzen

GitHub-Environment-Regeln, Live-Header, DNS und TLS von enkilab.eu, produktive Kuma-Zustellung und externe Projektanwendungen wurden nicht geprüft. Das Repository hat lokal kein konfiguriertes Remote. Scannergebnisse beziehen sich auf den geprüften Stand und den verfügbaren Datenbestand. Das Audit erfasste zunächst den Ausgangsstand. Die anschließende lokale Korrektur ist unten dokumentiert.

## Nachtrag vom 20. Dezember 2026

Die oben genannten Grenzen sind teilweise überholt: Das Repository hat ein Remote, die Website ist veröffentlicht, und DNS, TLS, Weiterleitungen und Live-Header wurden lesend geprüft (siehe [Prüfbericht](verification.md#live-stand-am-20-dezember-2026)). GitHub Pages sendet keine Content Security Policy, deshalb liefern die Seiten nun eine eigene als Meta-Element aus. Zusätzlich gibt es `/security.txt` und eine [Sicherheitsrichtlinie](../SECURITY.md). Seit dem 20. Dezember 2026 schützt ein Ruleset `main` (siehe [Betrieb](architecture.md#schutz-von-main-und-dependabot)), und Dependabot-Warnungen und -Sicherheitsupdates sind eingeschaltet. Ebenfalls seit diesem Tag sind die private Schwachstellenmeldung aktiv (erster Kontakt in `/security.txt`) und in den Repository-Einstellungen nur noch Merge-Commits erlaubt. Gemergte Branches löscht GitHub automatisch, und Dependabot-Versionsupdates decken die fixierten Actions ab. Die damals noch offenen Punkte (Pflichtreviewer, AAAA- und CAA-Einträge) behandelt der [Nachtrag vom 21. Dezember 2026](#nachtrag-vom-21-dezember-2026).

## Lokale Korrekturen

Der Workflow übergibt ausschließlich den statischen Build als Vergleichsdaten. Die veröffentlichte Website wird in einem eigenen Job ohne Produktions-Secrets geprüft. Der dort neu gebaute Validator prüft auch den erwarteten Commit auf beiden Sprachseiten. Die Kuma-Meldung läuft separat mit dem Adapter aus dem freigegebenen Commit und erhält nur den Status des Prüfjobs. Nur Erfolg meldet `up`. Fehlschlag, Abbruch, übersprungene Prüfung und unbekannter Status melden `down`.

Die beiden Jobs mit Kuma-Zugang referenzieren das Environment `production-monitoring`. Die Konfiguration dieses Environments und die Ablösung etwaiger Repository-Secrets im Zielrepository bleiben vor Veröffentlichung erforderlich. [Betriebsanleitung](architecture.md#freigabe-und-nachprüfung)

## Nachtrag vom 21. Dezember 2026

`github-pages` hat einen Pflichtreviewer, und Administratoren können die Freigabe nicht mehr umgehen. `production-monitoring` bleibt ohne Pflichtreviewer, damit der geplante Live-Check automatisch an Kuma meldet. Die Domain hat zusätzlich AAAA-Einträge und einen CAA-Eintrag, der nur Let's Encrypt erlaubt (siehe [Betrieb](architecture.md#environments-und-dns)).
