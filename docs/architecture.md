# Architektur und Betrieb

## Publikation und Gestaltung

Astro rendert beide Ausgaben aus einem gemeinsamen Katalog. Die deutsche Startseite benötigt keine Umleitung. Explizite Sprachlinks, Canonicals und hreflang verbinden die Ausgaben. Die Einträge kommen aus einer redaktionell gepflegten TypeScript-Datei. Ein GitHub-Ausfall blockiert weder Seitenaufrufe noch den lokalen Build. Die ausgelieferte Seite verwendet eingebettetes natives CSS und lokal ausgelieferte WOFF2-Schriften ohne Base64-Einbettung; Jost dient für Überschriften. Die Wortmarke ENKILAB ist eine statische Vektorgrafik aus Poiret One. Der Fließtext verwendet die Systemschrift. Rust läuft beim Prüfen und im Monitoring.

Die Gestaltung greift gedruckte Verzeichnisse der 1920er auf. Ein smaragdgrüner Titelbereich trägt das offizielle Enki-Emblem, Antikgold fasst den Einstieg und die Projektkacheln ein. Rauten und Doppellinien gliedern die Seite. Die Projektliste und die Fehlerseite zeigen elfenbeinfarbenen Text auf Anthrazit. Auf kleinen Displays wechselt die Liste auf eine Spalte. Das Emblem wurde aus Daniels vorhandener Datei `Art-déco-Emblem mit Enki-Profil.png` verkleinert und als WebP codiert.

Suchmaschinen erhalten eigene Titel und Beschreibungen pro Sprache. Die Sitemap führt beide Katalogseiten, robots.txt verweist darauf. Open Graph und die Karten-Metadaten verwenden das lokal ausgelieferte Vorschaubild mit Enki-Emblem und Wortmarke.

## Katalogauswahl vom 8. Dezember 2026

Namen, Sichtbarkeit und Beschreibungen stammen aus einem authentifizierten, lesenden Abgleich mit den [GitHub-Repositories](https://github.com/DanielEnki420?tab=repositories). Die öffentlichen Repository-Links stehen direkt in den Katalogeinträgen. AI World Championship wird auf ausdrücklichen Wunsch genannt. Sein Repository ist privat. Das OLIVERA-Ziel wurde anhand des Projekt-README geprüft. Als zusätzliche öffentliche Werkzeuge sind Atmotube Prometheus und Apple Notes to Pages aufgenommen. Vier Highlights stehen vor dem Katalog der eigenen öffentlichen Projekte. Forks fremder Projekte werden im Katalog ausgelassen. Themenlinks führen zu den jeweiligen Abschnitten. Das Profil-README ist über den GitHub-Link im Footer erreichbar. Die Vorschaubilder für Decolab und Ferrum Nova stammen aus den jeweiligen Projekt-READMEs. Für beide Grower Editions, DNS Blocklist Builder, Faktenchecker und Humanismus stammen die Screenshots aus den öffentlichen Browseransichten. Alle Vorschaubilder werden lokal als WebP ausgeliefert.

## Correctness Checks

Referenz ist [correctness-checks am fixierten Commit](https://github.com/DanielEnki420/correctness-checks/tree/764e4257b6aa937c1939872b4b4b98b5da52bba3). Das README definiert den funktionalen Prüfvertrag. Das Template initialisiert den Monitor, begrenzt die Laufzeit und meldet das Ergebnis. Die Core-Tests prüfen unter anderem zurückgewiesene Antworten, falsche Konfiguration, parallele Aufrufe und Abbrüche. Weitere Upstream-Suiten behandeln DNS, Backups, SMART und HTTP-JSON.

Aus diesem Stand liegen nur gemeinsame Shell-Bibliothek, Python-Parser für die Empfangsbestätigung, Kuma-Testserver, Lizenz und Revision im Repository. CI vergleicht alle übernommenen Dateien byteweise mit dem Pin. Der Adapter übergibt das Rust-Ergebnis an die Upstream-Funktionen. Diese verwalten Lock, Zeitlimits, Exit-Trap, Push sowie strikte Prüfung der JSON-Bestätigung. Exit 0 erfordert erfolgreichen Check und bestätigtes up, 1 meldet einen bestätigten fachlichen Fehler, 2 einen Konfigurations- oder Ausführungsfehler, 3 eine fehlende Zustellbestätigung.

Rust analysiert beide gerenderten HTML-Dokumente, prüft Sprachwechsel, Projektziele, Emblem und Rücknavigation. Die HTTP-Prüfung ruft beide Sprachseiten und das Emblem ab und vergleicht Status, Medientyp und Bytes mit dem geprüften Artefakt. Eine unbekannte URL muss die gebaute Fehlerseite mit Status 404 liefern. CI bettet den Git-SHA in beide Katalogseiten ein. Die exakte Inhaltsprüfung erkennt daher auch eine ältere Auslieferung. Pro Abruf gelten 3 Sekunden Verbindungsfrist, 8 Sekunden Gesamtfrist und ein 2-MiB-Limit.

## Freigabe und Nachprüfung

1. Im Zielrepository Pages auf GitHub Actions einstellen und die benutzerdefinierte Domain separat nach Freigabe konfigurieren. Die Pages-Umgebung auf `main` beschränken und einen Pflichtreviewer einrichten.
2. In GitHub vor dem ersten Lauf das Environment `production-monitoring` anlegen und ausschließlich für `main` freigeben. `KUMA_BASE` (HTTPS-Adresse bis einschließlich /api/push) und `CC_TOKEN_ENKILAB` als **Environment-Secrets** dort speichern. Bestehende Repository-Secrets mit denselben Namen müssen nach der Umstellung entfernt werden. Die Runner müssen Website und Monitor erreichen können. Zusätzliche Freigaben für dieses Environment können die Zustellung verzögern.
3. Der Workflow prüft Pushes und Pull Requests. Die Veröffentlichung erfordert einen manuellen Lauf auf `main` mit gesetzter Freigabeoption. Der Vorabjob prüft die Monitoring-Konfiguration mit den Environment-Secrets. Alle Gates laufen für denselben SHA. Der Deploy-Job erhält als einziger die Schreibrechte für Pages und OIDC.
4. Der Verifikationsjob checkt denselben SHA aus, baut den Rust-Validator neu und lädt die erwartete Site separat als reine Vergleichsdaten. Er prüft beide Sprachseiten auf den erwarteten SHA und vergleicht den veröffentlichten Inhalt. Dieser Job erhält keine Kuma-Secrets.
5. Nach erfolgreichem Deployment meldet ein separater Job den Verifikationsstatus an Kuma. Der Meldejob lädt keine Build-Artefakte und startet den Adapter aus dem freigegebenen SHA. Nur ein erfolgreicher Prüfjob ergibt `up`. Auch fehlgeschlagene Download-, Build- oder Vorbereitungsschritte ergeben `down`. Ein kompletter Workflow-Abbruch oder Runner-Ausfall kann die Meldung verhindern. Ein unabhängiger Heartbeat-Alarm deckt fehlende Zustellungen ab.

Für einen manuellen Zustelltest den EnkiLab-Workflow auf `main` mit `test_kuma_delivery=true` und `publish=false` starten. Nach erfolgreicher Qualitätsprüfung sendet der Runner über Tailscale einen als Test gekennzeichneten `up`-Heartbeat an den bestehenden EnkiLab-Monitor und prüft die Empfangsbestätigung. Der Test aktualisiert damit den Status des Monitors. Die Kombination mit `publish=true` bricht vor der Veröffentlichung ab. `check_monitoring=true` allein prüft den HTTPS-Zugang.

Die lokalen Fixture-Prozesse starten ohne geerbte Produktionsvariablen und verwenden temporäre Push-Tokens. Der Produktionsmodus hat ein festes HTTPS-Ziel. Seit dem 20. Dezember 2026 läuft eine regelmäßige Nachprüfung (seit dem 21. Dezember 2026 montags und donnerstags um 06:23 Uhr Europe/Berlin, ganzjährig gleich, Jobs `live-check` und `live-notify`). Zwei Läufe pro Woche, weil das Kuma-Fenster genau 7 Tage lang ist: Bei nur einem Lauf pro Woche machte schon eine kleine Verspätung von GitHub den Monitor rot, und am 21. Dezember hat GitHub den geplanten Lauf ganz ausgelassen. `live-check` liest die Build-Revision aus beiden Sprachseiten der Live-Website, verlangt einen einzigen Commit, der in `main` enthalten ist, baut genau diesen Commit wie ein Veröffentlichungslauf (mit den Rechtsangaben) und vergleicht alle Seiten, Bilder, Schriften und die Fehlerseite Byte für Byte mit https://enkilab.eu. Der Job erhält keine Kuma-Secrets. `live-notify` meldet nur dessen Ergebnis über den Adapter aus `main` an denselben Kuma-Push-Monitor wie die Veröffentlichung (Fenster 7 Tage). Ohne diesen Lauf wurde der Monitor nach jeder Woche ohne Veröffentlichung rot. Ein Merge ohne Veröffentlichung bleibt grün. `down` bedeutet: Die Live-Seite entspricht keinem veröffentlichten Commit von `main`, zum Beispiel nach einer Änderung der Rechtsangaben ohne neue Veröffentlichung oder wenn GitHub Pages andere Bytes ausliefert. Von Hand startet ein Lauf auf `main` mit `check_live=true` (ohne `publish` und `test_kuma_delivery`) dieselbe Prüfung.

## Schutz von `main` und Dependabot

Das Repository-Ruleset `main` gilt für den Standardbranch und hat keine Ausnahmen, auch nicht für Administratoren:

- Änderungen nur per Pull Request, gemergt ausschließlich als Merge-Commit. Approvals sind nicht verlangt, weil der einzige Maintainer eigene PRs nicht freigeben kann.
- Die Prüfung `quality` der GitHub-Actions-App (Integration 15368) muss erfolgreich sein. Der Branch muss dafür nicht auf dem neuesten Stand von `main` sein; den Gesamtstand prüft der Push-Lauf auf `main`.
- Löschen und Force-Push von `main` sind gesperrt.

Ein Override ist damit immer eine bewusste, protokollierte Änderung des Rulesets und nie ein stiller Admin-Merge. Notweg bei einem Ausfall externer Dienste, von denen `quality` abhängt (GitHub, raw.githubusercontent.com, Scanner-Downloads): das Ruleset unter Settings → Rules → Rulesets vorübergehend auf „Disabled“ stellen und danach wieder aktivieren.

Dependabot-Warnungen und -Sicherheitsupdates sind eingeschaltet. Seine PRs brauchen keine Secrets, weil der PR-Pfad nur `quality` ausführt. Die per Commit fixierten Actions im Workflow aktualisiert `.github/dependabot.yml`: monatlich am Monatsersten, alle Actions gebündelt in einem PR, nur Versionen, die mindestens sieben Tage alt sind. Dependabot ersetzt dabei den Commit-Pin. Achtung: Die PR-Prüfung `quality` führt nur Checkout, Node-Setup und die Qualitätsschritte aus. Updates von `upload-pages-artifact`, `upload-artifact`, `download-artifact`, `deploy-pages` und der Tailscale-Action laufen erst beim nächsten freigegebenen Pages-Lauf. Dessen Nachprüfung und Kuma-Meldung decken einen Fehler dort auf. npm und Cargo erhalten nur Sicherheitsupdates; ihre Versionswechsel bleiben manuell, weil Lockdateiänderungen beide Dependency-Scans brauchen. Der vendorte Correctness-Checks-Stand wird nicht von Dependabot verwaltet, siehe Abschnitt Correctness Checks.

## Environments und DNS

Stand 21. Dezember 2026, per GitHub-API und DNS-Abfrage bestätigt:

- `github-pages` ist nur für `main` freigegeben und hat Daniel als Pflichtreviewer. Eigene Läufe darf er freigeben, Administratoren können die Freigabe nicht umgehen (`can_admins_bypass: false`). Jeder Lauf mit `publish=true` wartet vor `deploy` auf „Review deployments“.
- `production-monitoring` ist nur für `main` freigegeben und hat bewusst keinen Pflichtreviewer. Sonst würde der geplante Job `live-notify` auf eine Freigabe warten, Kuma bliebe ohne Meldung und der Monitor würde nach sieben Tagen rot. Das Tor zur Veröffentlichung ist `github-pages`.
- Der Live-Check läuft mit `timezone: Europe/Berlin` ganzjährig montags und donnerstags um 06:23 Uhr.
- DNS: vier A- und vier AAAA-Einträge von GitHub Pages für die Apex-Domain, `www` als CNAME auf `danielenki420.github.io`. Der CAA-Eintrag `0 issue "letsencrypt.org"` erlaubt nur Let's Encrypt, das GitHub Pages für eigene Domains verwendet; für `www` gilt über den CNAME die CAA-Regel von GitHub. Die Zone ist per DNSSEC signiert. SPF `-all` und DMARC `p=reject` sperren Mailversand im Namen der Domain. Wechselt GitHub Pages die Zertifizierungsstelle, muss der CAA-Eintrag angepasst werden, sonst scheitert die Zertifikatserneuerung.

## Content Security Policy

GitHub Pages erlaubt keine eigenen Antwort-Header. Jede erzeugte HTML-Seite trägt deshalb direkt nach `charset` eine Richtlinie als `<meta http-equiv="Content-Security-Policy">`: `default-src 'none'; img-src 'self'; font-src 'self'; style-src 'unsafe-inline'; base-uri 'none'; form-action 'none'`. Astro bettet alles CSS ein (`inlineStylesheets: 'always'`); Hashes würden sich bei jedem Build ändern, ohne Skripte ist `'unsafe-inline'` für Styles vertretbar. Nur Produktionsbuilds setzen die Richtlinie, weil der Astro-Entwicklungsserver eigene Skripte einbindet.

Rust prüft auf allen sieben HTML-Seiten genau eine Richtlinie mit exaktem Inhalt vor jedem `style`-, `link`- oder `script`-Element. Manifest-Links und `data:`-Verweise sind Fehler, weil die Richtlinie sie stillschweigend blockieren würde. Grenzen: Ein Meta-Element kann `frame-ancestors` nicht setzen, die Seite ist also nicht gegen Einbettung in fremde Frames geschützt. Das `apple-touch-icon` lädt das Betriebssystem außerhalb der Richtlinie.

Das Emblem im Titelbereich lädt mit `fetchpriority="high"` und ohne Lazy Loading; Rust prüft beides.

## security.txt

`public/.well-known/security.txt` und `public/security.txt` sind byte-identisch und nennen als Kontakt zuerst die private Schwachstellenmeldung von GitHub, danach das Impressum (DE/EN), bevorzugte Sprachen, die [Sicherheitsrichtlinie](../SECURITY.md) und ein festes `Expires`. Die E-Mail-Adresse bleibt außerhalb des Repositorys. Ausgeliefert wird die Datei unter `/.well-known/security.txt` nach RFC 9116 und als Kopie unter `/security.txt` für ältere Clients; beide `Canonical`-Zeilen nennen diese Adressen, die `.well-known`-Adresse zuerst. GitHub Pages kann nicht umleiten, deshalb ist die Kopie identisch statt eine Weiterleitung.

`actions/upload-pages-artifact` ab v5 lässt versteckte Pfade nur mit `include-hidden-files: true` ins Pages-Archiv; dasselbe gilt für `actions/upload-artifact` beim Vergleichsartefakt `verify-published`. Beide Schritte setzen den Schalter. Weil damit grundsätzlich versteckte Dateien mitgehen könnten, lehnt Rust in `dist` jeden versteckten Pfad außer `.well-known/security.txt` und jeden symbolischen Link ab (das Archiv löst Links auf). Nach dem Upload prüft ein eigener Schritt das tatsächlich erzeugte `artifact.tar`: Es muss `./.well-known/security.txt` und `./security.txt` enthalten und darf keinen anderen versteckten Pfad enthalten. Fehlt der Schalter, etwa nach einem Dependabot-Update, schlägt dieser Schritt vor dem Deploy fehl.

Der Build-Check lehnt voneinander abweichende Kopien, fehlende HTTPS-Kontakte, ein falsches `Canonical`, ein ungültiges, abgelaufenes oder mehr als 366 Tage entferntes `Expires` ab. Die Live-Prüfung vergleicht beide Adressen byteweise und meldet zusätzlich ab 30 Tagen vor Ablauf `down`, damit Kuma rechtzeitig an die Verlängerung erinnert. Die Prüfzeit lässt sich für Tests mit `ENKILAB_CHECK_NOW` (Unix-Sekunden) festlegen.

## Impressum und Datenschutz

Die deutschen und englischen Rechtstexte sind über den Footer erreichbar. Für die lokale Vorschau kommen Name, Anschrift und öffentliche Kontaktadresse aus der ignorierten `.env` (`LEGAL_NAME`, `LEGAL_ADDRESS`, `LEGAL_EMAIL`). Astro schreibt die Angaben in das öffentliche HTML. Fehlt eine Angabe, erscheint der Entwurfsvermerk.

Für den manuellen Pages-Publish auf `main` müssen die Repository-Secrets `LEGAL_NAME`, `LEGAL_ADDRESS` und `LEGAL_EMAIL` gesetzt sein. Nach dem Qualitätslauf baut der Workflow mit diesen Werten erneut und prüft Anbietername, Anschrift und E-Mail-Link auf beiden Impressums- und Datenschutzseiten. Erst danach lädt er das geprüfte Artefakt hoch.

## Responsive Bildressourcen

Die Original-WebP-Dateien bleiben unverändert. Die Originalgrafik des Emblems (PNG, rund 1 MB) liegt als Quelldatei unter `assets/source/` und wird weder gebaut noch ausgeliefert. `node scripts/responsive-images.mjs --generate` erzeugt kleinere Varianten (Logo 160/320 px, Projektbilder 320/640/768 px), ohne hochzuskalieren. Eine Projektvariante, die nicht kleiner ist, wird ausdrücklich ausgelassen. Das Manifest enthält Abmessungen, Dateigrößen und SHA-256-Prüfsummen; Astro verwendet `srcset` und `sizes`. Das Quality Gate prüft alle Manifestdateien mit Sharp auf vollständige Dekodierbarkeit, Abmessungen und Integrität. Rust prüft zusätzlich die erzeugten HTML-Referenzen und die WebP-Container im Build; die Live-Prüfung vergleicht alle verwendeten responsiven Bilddateien byteweise. Fehlende, abgeschnittene oder falsch referenzierte Varianten sind Fehler. Bei Bildänderungen das Manifest bewusst neu erzeugen und prüfen.

## Lokale Schriftressourcen

Jost und Poiret One werden unverändert aus `public/fonts/` ausgeliefert; `font-display: swap` bleibt erhalten. Die bestehenden SIL-OFL-Lizenzdateien bleiben erhalten. Rust prüft die lokalen Referenzen im Katalog, die WOFF2-Signatur und deklarierte Containerlänge. Die Live-Prüfung vergleicht beide ausgelieferten Fonts inklusive HTTP-Status und MIME-Typ mit dem geprüften Build. Gegenproben prüfen fehlende Dateien, falsche Referenzen und abgeschnittene Container. Dies ist keine vollständige Glyphen- oder Font-Decoder-Prüfung.

## Initialer Datentransfer

Alle Projektvorschaubilder verwenden natives Lazy Loading; das Enki-Emblem im Titelbereich bleibt ohne Lazy Loading. Ein separates 48 × 48 Pixel großes WebP-Favicon (maximal 4 KiB) ersetzt die bisherige Originalgrafik als Browser-Icon. Das Bildmanifest enthält auch seine Prüfsumme, Abmessungen und Dateigröße. Sharp prüft die vollständige Dekodierung; Rust prüft die eindeutige Icon-Referenz, den Container, das Größenbudget und Lazy Loading sowie die Live-Auslieferung der Bildressourcen. Neue Projektvarianten werden nur erzeugt, wenn sie nicht hochskalieren und Bytes sparen. Die ursprünglichen Bilder und vorhandenen Varianten bleiben beim einmaligen `--extend` unverändert. Tatsächlicher Datentransfer und Ladezeiten werden separat mit Lighthouse gemessen.
