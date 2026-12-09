# Prüfbericht v0.1.0

Lokale Umgebung am 8. Dezember 2026: macOS arm64, Node 22.23.4 und Rust 1.100.1. Der Arbeitsordner war anfangs leer. Die Implementierung liegt auf dem separaten lokalen Branch `feat/enkilab-v0.1.0`.

| Prüfung | Beobachtung |
| --- | --- |
| Rust | Formatcheck und Clippy mit Warnungen als Fehler bestanden. Alle drei Rust-Unit-Tests bestanden. |
| Astro | npm ci, Astro Check und Produktionsbuild bestanden. Der Build erzeugt die deutsche und englische Ausgabe sowie die Fehlerseite. |
| Artefakt | Der Rust-Validator akzeptierte dist und lehnte eine beschädigte englische Navigation ab. |
| HTTP und Monitoring | Ein intakter Build ergab bestätigtes up. Die lokale Simulation einer falschen Fehlerseite und einer veränderten englischen Seite ergab jeweils bestätigtes down. Eine HTTP-200-Antwort mit ok=false führte zu Exit 3. |
| Upstream | Alle vier übernommenen Dateien stimmten byteweise mit dem gepinnten Checkout überein. Die separat ausgeführte Core-Suite meldete 99 bestandene Assertions. |
| Dependencies | OSV meldete zunächst RUSTSEC-2025-0057 für das transitiv eingebundene fxhash. Nach Aktualisierung von scraper auf 0.29.0 enthielt die Lockdatei fxhash nicht mehr. Der erneute OSV-Abgleich beider Lockdateien meldete keine Treffer. |
| Secrets | Gitleaks prüfte die lokal vorhandene Git-Historie, die Projektdateien und den Ausgabeordner. Kein Fund in diesem Lauf. |
| Workflow | Actionlint 1.7.7 akzeptierte den Workflow. ShellCheck und Pyflakes waren beim Lint-Aufruf deaktiviert. |
| Layout | Beide Sprachen wurden mit Headless Chromium über Loopback gerendert. Sichtkontrolle bei 320 Pixeln (Deutsch) und 1280 Pixeln (Englisch). |

## Katalogabgleich am 9. Dezember 2026

- Die elf eigenen öffentlichen Projekt-Repositories auf GitHub sind im Katalog enthalten. Das Profil-Repository ist im Footer verlinkt. Der einzige öffentliche Fork ist ausgelassen. AI World Championship steht mit Screenshot im Katalog. Das Repository ist privat. OLIVERA ist eine externe Plattform mit getrennten deutschen und englischen Zielen.
- Alle 21 unterschiedlichen externen Links aus den beiden gebauten Seiten lieferten beim HTTPS-Abruf einen erfolgreichen Status. Bei OLIVERA stimmte die Sprache des Ziels mit der Katalogsprache überein. Der Abruf prüft die Erreichbarkeit der Ziele.
- Headless Chromium bestätigte den sichtbaren Fokus, den Sprung zum Katalog, alle sechs Themenziele, deren Fokusübergabe und den Sprachwechsel bei 390 und 1280 Pixeln in beiden Sprachversionen. Die Links in den Kacheln haben projektspezifische zugängliche Namen.
- Vor der nächsten Veröffentlichung die öffentlichen Repositories erneut auf Sichtbarkeit, Fork- und Archivstatus prüfen. Aus den erzeugten deutschen und englischen Seiten die Projekt-, Anleitungs- und Quellcodeziele mit HTTPS aufrufen und öffentliche App-Ziele bei Bedarf im Browser prüfen.

## Stand für GitHub am 9. Dezember 2026

Der aktuelle Arbeitsstand bestand das vollständige Pflichtgate. Der getrennte Meldeadapter wurde mit Erfolg, Fehler, Abbruch, übersprungener Prüfung, unbekanntem Status und abgelehnter Kuma-Bestätigung getestet. Die Live-Prüfroutine lehnte eine veraltete englische Build-Revision vor dem HTTPS-Aufruf ab. Für die SEO-Änderungen wurden die Metadaten beider Sprachseiten, die Zuordnung der Sitemap und das 1200 × 630 Pixel große Vorschaubild im erzeugten Build geprüft.

## Footer und Rechtsseiten

Der erste öffentliche GitHub-Actions-Lauf auf `main` bestand das Qualitätsgate. Die Deployment- und Monitoring-Jobs wurden beim Push wie vorgesehen übersprungen. [GitHub-Actions-Lauf](https://github.com/DanielEnki420/enkilab/actions/runs/48261681115)

Der neue lokale Stand bestand die Pflichtprüfungen. Impressum und Datenschutz wurden in beiden Sprachen in der lokalen Vorschau geprüft. Die Anbieterdaten kommen aus der ignorierten lokalen `.env`. Der öffentliche Quellcode enthält dafür nur die Namen der Konfigurationsvariablen.

## Ausstehend und Grenzen

Pages-Berechtigungen, Umgebungsreview, Custom Domain, DNS, Produktions-Kuma und die Nachprüfung der veröffentlichten Website sind ungetestet. Die Funktionstests prüfen die eigenen Seiten und die Ziele ihrer Verweise. Die Funktion externer Projekte liegt außerhalb des Tests. Der exakte Bytevergleich setzt voraus, dass ein vorgeschalteter Dienst HTML und Bilddaten unverändert ausliefert.

Die weiteren Upstream-Fachsuiten und die Docker-Integration mit echtem Kuma wurden nicht ausgeführt. Die Layoutprüfung umfasst weder eine manuelle Screenreader-Prüfung noch eine vollständige WCAG-Bewertung. Die Scannerergebnisse beziehen sich auf den geprüften Stand und den verfügbaren Datenbestand. Es erfolgte keine Veröffentlichung.
