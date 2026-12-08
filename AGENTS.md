# EnkiLab

Auf einem eigenen Branch arbeiten. Vor jeder Änderung Repository, Arbeitsstand und betroffene Verträge lesen. Push, Merge, Release, DNS und produktive Veröffentlichung erfordern Daniels ausdrückliche Freigabe.

## Architektur und Quellen

Astro erzeugt statisches HTML mit nativem CSS. Beide Sprachen, sichtbarer Tastaturfokus, Sprunglink und semantische Überschriften gehören zum Lieferumfang. Alle öffentlichen Ressourcen lokal ausliefern. Keine Telemetrie, Datenbank oder Client-Frameworks integrieren.
Projektbeschreibung, Sichtbarkeit und Ziel vor Änderungen am Katalog anhand des tatsächlichen Repositories überprüfen. Private Links und Betriebsdaten verbleiben außerhalb des Katalogs. Das bestehende Emblem beibehalten.

## Verbindliche Qualität

Vor Abschluss scripts/quality.sh vollständig ausführen. Fehler, fehlende Programme, Zeitüberschreitungen, übersprungene Pflichtprüfungen und unbestätigte Zustellung sind fehlgeschlagene Prüfungen. Änderungen am Prüfvertrag benötigen positive und gezielt fehlschlagende Gegenproben. Änderungen an Lockdateien erfordern beide Dependency-Scans. Versionswechsel des Monitorings benötigen einen vollen Commit-Pin, Originaldateivergleich, Upstream-Lizenz und Adaptertests.
Testläufe verwenden temporäre Konfiguration, Loopback und ein leeres Prozessumfeld für den Monitor. Produktionszugangsdaten ausschließlich in den Produktionsschritten verwenden. Auf einen erfolgreichen Build folgen Artefaktprüfung und nach Freigabe eine getrennte Prüfung der veröffentlichten Inhalte.

## Zweitmeinung

Eigene Fakten, Befehle und Zahlen erneut prüfen und die Sicherheit benennen. Unsicheres oder ausdrücklich zu Prüfendes mit einer unabhängigen Quelle abgleichen. Vor riskanten Änderungen, Produktions-, Sicherheits-, Finanz- oder projektübergreifenden Architekturentscheidungen sowie bei festgefahrener Fehlersuche einen Advisor konsultieren. Ergebnisse, Grenzen und offene Risiken konkret dokumentieren.
