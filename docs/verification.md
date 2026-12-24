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

## Live-Stand am 20. Dezember 2026

Lesender Abgleich von GitHub-API, DNS und HTTPS ohne Änderungen an Einstellungen:

- GitHub Pages baut per Workflow, Custom Domain `enkilab.eu` ist verifiziert, HTTPS ist erzwungen. Das Zertifikat gilt für `enkilab.eu` und `www.enkilab.eu` bis 9. März 2027. `www` und `http` leiten mit 301 auf `https://enkilab.eu/` um, eine unbekannte Adresse liefert die eigene Fehlerseite mit 404.
- Ausgeliefert war Revision `f4a36ac`. Der Live-Check-Lauf [50623067545](https://github.com/DanielEnki420/enkilab/actions/runs/50623067545) war erfolgreich. Alle 20 externen Ziele der Katalogseiten antworteten mit 200.
- DNS: vier A-Einträge von GitHub Pages, keine AAAA- und keine CAA-Einträge. SPF `-all` und DMARC `p=reject` verhindern Mailversand im Namen der Domain.
- Repository: `main` ohne Branch-Schutz oder Ruleset. Die Environments `github-pages` und `production-monitoring` sind auf Branches beschränkt, haben aber keinen Pflichtreviewer. Secret Scanning und Push Protection sind aktiv, Dependabot-Warnungen und -Sicherheitsupdates nicht.

## CSP, Emblem-Priorität und security.txt am 20. Dezember 2026

`scripts/quality.sh` lief lokal vollständig durch (macOS arm64, Rust 1.100.1, Node 22.23.4, OSV-Scanner 2.7.1, Gitleaks 8.30.1). Sechs Rust-Unit-Tests bestanden, darunter Kalender-Rundlauf, ungültige `Expires`-Formate und die Reihenfolge der Richtlinie. Die funktionalen Gegenproben lehnten gezielt ab: fehlende, doppelte, veränderte und zu spät stehende Richtlinie, Manifest-Link, `data:`-Bild, fehlende Richtlinie auf Fehler-, Impressums- und Datenschutzseite, Emblem ohne `fetchpriority` oder mit Lazy Loading sowie bei security.txt abgelaufenes, zu fernes, ungültiges und doppeltes `Expires`, fehlenden oder unverschlüsselten Kontakt und falsches `Canonical`. Mit fester Prüfzeit 29 Tage vor Ablauf bestand der Build-Check und die Live-Prüfung meldete den Verlängerungsbedarf; 31 Tage vorher bestand auch sie. Eine fehlende security.txt ergab im Fixture bestätigtes `down`.

In Chromium über Loopback zeigte die Konsole keine CSP-Verstöße; beide Schriften luden und alle sichtbaren Bilder wurden dargestellt. Ein Advisor empfahl die Ablage unter `/security.txt` statt eines Umbaus des Pages-Uploads in derselben Änderung sowie die festlegbare Prüfzeit.

## Veröffentlichung und Repository-Schutz am 20. Dezember 2026

- Der freigegebene Pages-Lauf [50671331662](https://github.com/DanielEnki420/enkilab/actions/runs/50671331662) veröffentlichte Revision `c4fbae9`. Alle Jobs von `quality` bis `notify` waren erfolgreich. Eine separate Abfrage bestätigte die Richtlinie auf allen sieben Seiten, `fetchpriority="high"` auf beiden Katalogseiten sowie `/security.txt` mit Status 200, `text/plain` und identischen Bytes.
- Dependabot-Warnungen und -Sicherheitsupdates sind eingeschaltet. Beim Einschalten bestanden keine offenen Warnungen.
- Das Ruleset `main` gilt für den Standardbranch ohne Ausnahmen. `GET /rules/branches/main` lieferte die vier erwarteten Regeln. Ein Push-Test auf `main` wurde nicht ausgeführt, weil er im Fehlerfall einen öffentlichen Commit erzeugen würde. GitHub ergänzte die Vorgabe `require_extra_approval_for_unattributed_changes: true`. Nach einer Drittquelle greift sie nur, wenn mindestens ein Approval verlangt ist; das ist hier nicht der Fall.
- Die private Schwachstellenmeldung ist eingeschaltet (`GET /private-vulnerability-reporting` lieferte `enabled: true`); die Security-Seite zeigt „Report a vulnerability“, ohne Anmeldung leitet das Formular zum Login um. Squash- und Rebase-Merges sind in den Repository-Einstellungen abgeschaltet, Merge-Commits erlaubt. Gemergte Branches werden automatisch gelöscht (`delete_branch_on_merge: true`). `.github/dependabot.yml` ist mit Ruby als YAML geprüft; die Schlüssel `cooldown` (1–90 Tage) und `interval: monthly` entsprechen der Dependabot-Referenz. Ob GitHub die Datei annimmt, zeigt sich erst nach dem Merge auf `main` unter Insights → Dependency graph → Dependabot.
- Ein Advisor empfahl, keine Ausnahme einzutragen, auf die strikte Aktualitätsprüfung zu verzichten und den Notweg zu dokumentieren.

## security.txt unter /.well-known/ am 20. Dezember 2026

`scripts/quality.sh` lief vollständig durch. Neue gezielte Gegenproben lehnten ab: abweichende und fehlende `.well-known`-Kopie (live bestätigtes `down`), fehlende `.well-known`-Zeile in `Canonical`, versteckte Pfade `.env`, `projects/.DS_Store`, `.well-known/other.txt` und `.git/config` sowie einen symbolischen Link im Artefakt. Vier absichtliche Abschwächungen des Validators (ohne Versteckt-Prüfung, ohne Gleichheitsprüfung, ohne Live-Abruf der `.well-known`-Adresse, ohne Link-Prüfung) ließen die Funktionstests jeweils scheitern.

Die neue Archivprüfung wurde in einem Debian-Container mit GNU tar und denselben Argumenten wie `upload-pages-artifact` v5 ausgeführt: Mit `include-hidden-files: true` bestand sie, mit zusätzlicher `.env` und mit dem alten Ausschluss `--exclude=.[^/]*` schlug sie fehl. Ein Advisor bestätigte die Kopie statt Symlink oder Astro-Endpunkt und wies auf den fehlenden Schalter beim Vergleichsartefakt, die Archivprüfung und die Link-Prüfung hin; alle drei sind umgesetzt. Ob GitHub Pages `/.well-known/` ausliefert, belegt erst die Live-Prüfung des nächsten freigegebenen Pages-Laufs.

## Astro 7.5.2 am 20. Dezember 2026

Astro wurde von 7.4.14 auf 7.5.2 aktualisiert (Release vom 15. Dezember 2026); laut Changelog nur neue Optionen für Server-Islands, Build-Portabilität und Content-Collections sowie Fehlerkorrekturen. In der Lockdatei änderten sich 62 Pakete, vor allem Astro-Compiler 0.6.0 und Rolldown 1.5.1. Alle Einträge stammen aus `registry.npmjs.org` und tragen eine Integritätsprüfsumme. Der Produktionsbuild mit gleicher Revision und gleichen lokalen Angaben war byte-identisch zum Build mit 7.4.14. `npm audit` und OSV für beide Lockdateien meldeten keine Funde; `scripts/quality.sh` lief vollständig durch.

## DNS, Environments und Repository-Einstellungen am 21. Dezember 2026

- Beim DNS-Anbieter wurden für `enkilab.eu` vier AAAA-Einträge (`2606:50c0:8000::153` bis `2606:50c0:8003::153`) und `0 issue "letsencrypt.org"` als CAA angelegt. Der autoritative Nameserver sowie 1.1.1.1 und 8.8.8.8 liefern alle Einträge aus; A-Einträge und `www`-CNAME blieben unverändert, die DNSSEC-Validierung gelingt. Die Website antwortet über IPv4 mit 200, `www` leitet mit 301 weiter, GitHub Pages meldet das Zertifikat als `approved`. Die Erreichbarkeit über IPv6 wurde nicht geprüft, weil dem Prüfrechner IPv6 fehlt. Ein Advisor hatte die Werte und die CAA-Wirkung auf `www` vorab bestätigt.
- `github-pages`: Pflichtreviewer eingerichtet und Admin-Umgehung abgeschaltet, beides per API zurückgelesen. Ob ein Veröffentlichungslauf tatsächlich auf die Freigabe wartet, belegt erst der nächste Lauf.
- Der Zeitplan des Live-Checks nutzt `timezone: Europe/Berlin` (PR #16). Seit PR #18 läuft er montags und donnerstags. Belegt ist der Zeitplan erst mit dem ersten geplanten Lauf, erwartet am 24. Dezember 2026.
- Die Originalgrafik des Emblems liegt unter `assets/source/` statt in der Repository-Wurzel (PR #15); der Build blieb unverändert.
- Repository: Homepage `https://enkilab.eu`, Topics `astro`, `github-pages`, `portfolio`, `rust`, `static-site`; Wiki und Projects sind abgeschaltet.

## Gesamtprüfung am 21. Dezember 2026

- Befund: Die Live-Prüfung verglich nicht alle Dateien. Ein absichtlich zerstörtes Impressum, OLIVERA-Logo und eine zerstörte Sitemap bestanden im Fixture. Die Dokumentation behauptete das Gegenteil. Jetzt wird jede Datei des Artefakts verglichen.
- Ein unabhängiger Abgleich aller 55 Dateien von https://enkilab.eu mit einem Neubau von Revision `8b0c89f` ergab keine Abweichung; der erweiterte Validator bestand gegen die Live-Website in rund 8 Sekunden.
- Gegenproben: Jede Datei wird im Fixture einzeln verändert und muss mit einer Meldung scheitern, die nur die Adresse nennt. Fehlende Pflichtdateien, eine zusätzliche HTML-Seite, unbekannte Dateitypen, Dateinamen mit Leerzeichen und Dateien über 2 MiB lehnt der Build-Check ab. Sechs absichtliche Abschwächungen des Validators ließen die Funktionstests jeweils scheitern.
- `scripts/quality.sh` lief vollständig durch (sieben Rust-Tests). In Chromium zeigten alle sieben Seiten bei 320, 390, 768 und 1280 Pixeln keinen horizontalen Überlauf, keine defekten Bilder, keine doppelten IDs und keine toten Sprungziele; der Sprunglink ist per Tastatur sichtbar.
- Ein Advisor bestätigte den Ansatz und ergänzte Pflichtdateien, feste Medientypen und die Größengrenze. Sein Vorschlag, Netzfehler einmal zu wiederholen, ist nicht umgesetzt: Mehr Abrufe erhöhen das Risiko eines einzelnen Fehlalarms leicht.
- Der Workflow änderte sich nur in Kommentaren (Versionsangaben an den Commit-Pins, je per GitHub-API bestätigt). Actionlint wurde nicht ausgeführt.

## domutils und css-select am 24. Dezember 2026

- Befund: Für `domutils` 3.2.2 (über Astro → `svgo` → `css-select`) sind sechs Schwachstellen veröffentlicht, höchster CVSS-Wert 7,5. `scripts/quality.sh` scheiterte damit am OSV-Scan. Das Paket läuft nur beim Build und wird nicht ausgeliefert.
- Der Dependabot-Lauf [51506360584](https://github.com/DanielEnki420/enkilab/actions/runs/51506360584) fand keinen Weg ohne Rückstufung von Astro auf 5.15.9. Deshalb legt `overrides` in `package.json` `css-select` auf 7.0.0 fest; damit wird `domutils` 4.1.2 installiert. In der Lockdatei änderten sich neun Pakete, alle aus `registry.npmjs.org` mit Integritätsprüfsumme.
- Der Produktionsbuild mit gleicher Revision und gleichen lokalen Angaben war byte-identisch zum Build ohne Override. `npm audit` und OSV für beide Lockdateien meldeten danach keine Funde; `scripts/quality.sh` lief vollständig durch.
- Grenze: `svgo` 4.1.0 verlangt offiziell `css-select` ^6.0.0. Eine kleine Test-SVG mit CSS-Selektoren ergab mit beiden Versionen dieselbe Ausgabe; die Testsuite von `svgo` wurde nicht ausgeführt. Der Override kann entfallen, sobald `svgo` selbst eine korrigierte Version verlangt.

## Ausstehend und Grenzen

Custom Domain, DNS, TLS und die Nachprüfung der veröffentlichten Website sind seit der Veröffentlichung belegt (siehe Live-Stand). `github-pages` hat einen Pflichtreviewer, `production-monitoring` bewusst nicht (siehe [Betrieb](architecture.md#environments-und-dns)). Die Funktionstests prüfen die eigenen Seiten und die Ziele ihrer Verweise. Die Funktion externer Projekte liegt außerhalb des Tests. Der exakte Bytevergleich setzt voraus, dass ein vorgeschalteter Dienst HTML und Bilddaten unverändert ausliefert.

Die weiteren Upstream-Fachsuiten und die Docker-Integration mit echtem Kuma wurden nicht ausgeführt. Die Layoutprüfung umfasst weder eine manuelle Screenreader-Prüfung noch eine vollständige WCAG-Bewertung. Die Scannerergebnisse beziehen sich auf den geprüften Stand und den verfügbaren Datenbestand.
