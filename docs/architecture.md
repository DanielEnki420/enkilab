# Architektur und Betrieb

## Publikation und Gestaltung

Astro rendert beide Ausgaben aus einem gemeinsamen Katalog. Die deutsche Startseite benötigt keine Umleitung. Explizite Sprachlinks, Canonicals und hreflang verbinden die Ausgaben. Die Einträge kommen aus einer redaktionell gepflegten TypeScript-Datei. Ein GitHub-Ausfall blockiert weder Seitenaufrufe noch den lokalen Build. Die ausgelieferte Seite verwendet eingebettetes natives CSS und die eingebettete geometrische Schrift Jost für Wortmarke und Überschriften. Der Fließtext verwendet die Systemschrift. Rust läuft beim Prüfen und im Monitoring.

Die Gestaltung greift gedruckte Verzeichnisse der 1920er auf. Ein smaragdgrüner Titelbereich trägt das offizielle Enki-Emblem, feine Doppellinien gliedern die elfenbeinfarbene Projektliste. Anthrazit dient als Lesefarbe. Auf kleinen Displays wechselt die Liste auf eine Spalte. Das Emblem wurde aus Daniels vorhandener Datei `Art-déco-Emblem mit Enki-Profil.png` verkleinert und als WebP codiert.

## Katalogauswahl vom 8. Dezember 2026

Namen, Sichtbarkeit und Beschreibungen stammen aus einem authentifizierten, lesenden Abgleich mit den [GitHub-Repositories](https://github.com/DanielEnki420?tab=repositories). Die öffentlichen Repository-Links stehen direkt in den Katalogeinträgen. AI World Championship wird auf ausdrücklichen Wunsch genannt. Sein Repository ist privat. Das OLIVERA-Ziel wurde anhand des Projekt-README geprüft. Als zusätzliche öffentliche Werkzeuge sind Atmotube Prometheus und Apple Notes to Pages aufgenommen. Das Verzeichnis ist eine Auswahl.

## Correctness Checks

Referenz ist [correctness-checks am fixierten Commit](https://github.com/DanielEnki420/correctness-checks/tree/764e4257b6aa937c1939872b4b4b98b5da52bba3). Das README definiert den funktionalen Prüfvertrag. Das Template initialisiert den Monitor, begrenzt die Laufzeit und meldet das Ergebnis. Die Core-Tests prüfen unter anderem zurückgewiesene Antworten, falsche Konfiguration, parallele Aufrufe und Abbrüche. Weitere Upstream-Suiten behandeln DNS, Backups, SMART und HTTP-JSON.

Aus diesem Stand liegen nur gemeinsame Shell-Bibliothek, Python-Parser für die Empfangsbestätigung, Kuma-Testserver, Lizenz und Revision im Repository. CI vergleicht alle übernommenen Dateien byteweise mit dem Pin. Der Adapter übergibt das Rust-Ergebnis an die Upstream-Funktionen. Diese verwalten Lock, Zeitlimits, Exit-Trap, Push sowie strikte Prüfung der JSON-Bestätigung. Exit 0 erfordert erfolgreichen Check und bestätigtes up, 1 meldet einen bestätigten fachlichen Fehler, 2 einen Konfigurations- oder Ausführungsfehler, 3 eine fehlende Zustellbestätigung.

Rust analysiert beide gerenderten HTML-Dokumente, prüft Sprachwechsel, Projektziele, Emblem und Rücknavigation. Die HTTP-Prüfung ruft beide Sprachseiten und das Emblem ab und vergleicht Status, Medientyp und Bytes mit dem geprüften Artefakt. Eine unbekannte URL muss die gebaute Fehlerseite mit Status 404 liefern. CI bettet den Git-SHA in beide Katalogseiten ein. Die exakte Inhaltsprüfung erkennt daher auch eine ältere Auslieferung. Pro Abruf gelten 3 Sekunden Verbindungsfrist, 8 Sekunden Gesamtfrist und ein 2-MiB-Limit.

## Freigabe und Nachprüfung

1. Im Zielrepository Pages auf GitHub Actions einstellen und die benutzerdefinierte Domain separat nach Freigabe konfigurieren. Die Pages-Umgebung auf main beschränken und einen Pflichtreviewer einrichten.
2. Einen Push-Monitor in Kuma bereitstellen. Repository-Secrets `KUMA_BASE` (HTTPS-Adresse bis einschließlich /api/push) und `CC_TOKEN_ENKILAB` (nur Token) setzen. Der Runner muss Website und Monitor erreichen können.
3. Der Workflow prüft Pushes und Pull Requests. Zur Veröffentlichung den manuellen Lauf auf main mit gesetzter Option zur Veröffentlichung freigeben. Alle Gates laufen für denselben SHA. Ein eigener Job prüft das Vorhandensein der Produktionskonfiguration. Der Deploy-Job erhält als einziger die Schreibrechte für Pages und OIDC.
4. Der Folgejob lädt die geprüften Dateien und den zugehörigen Linux-Validator aus demselben Lauf und prüft das öffentliche HTTPS-Ziel. Ein Fehler nach Veröffentlichung markiert den Lauf rot. Eine Rücknahme oder erneute Veröffentlichung benötigt eine eigene Freigabe.

Die lokalen Fixture-Prozesse starten ohne geerbte Produktionsvariablen und verwenden temporäre Push-Tokens. Der Produktionsmodus hat ein festes HTTPS-Ziel. Für regelmäßig wiederholtes externes Monitoring kann der Betreiber denselben Produktionsadapter mit Prüfbinary und dist des freigegebenen Builds ausführen. Intervall und Kuma-Heartbeat sind dabei gemeinsam einzurichten.
