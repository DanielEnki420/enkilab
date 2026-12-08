# EnkiLab.eu · v0.1.0

Zweisprachiges Projektverzeichnis von Daniel Enki. Die deutsche Ausgabe liegt unter `/`, die englische unter `/en/`. OLIVERA führt auf die eigenständige Plattform. Eine gemeinsame Fehlerseite bietet den Rückweg in beide Ausgaben.

## Lokal starten

Mit Node 22.23.4 und npm im Repository ausführen.

```sh
npm ci
npm run dev
```

`npm run build` erzeugt die Website in `dist/`. Der Rust-Validator lässt sich separat ausführen.

```sh
cargo run --locked -- dist dist
```

## Verifikation und Betrieb

`scripts/quality.sh` führt die lokalen Pflichtgates in derselben Reihenfolge wie CI aus. Benötigt werden Rust 1.100.1 mit Clippy und rustfmt, Node/npm, Bash, Git, curl, Python 3, GNU timeout, OSV-Scanner 2.7.1 und Gitleaks 8.30.1. Registry- und OSV-Zugriff sowie lokale TCP-Ports müssen verfügbar sein. Der Scanner-Installer unter `scripts/` ist für den Linux-x86_64-Runner vorgesehen.

Architektur, Quellen, Monitoringvertrag und manuelle Veröffentlichung stehen in [Architektur und Betrieb](docs/architecture.md). Der [Prüfbericht](docs/verification.md) nennt die tatsächlich ausgeführten Prüfungen.

## Lizenz

Der EnkiLab-Quellcode steht unter der [MIT-Lizenz](LICENSE). Das Originalemblem im Projektordner und seine Webfassung in `public/enki.webp` sind davon ausgenommen. Die übernommenen Correctness-Checks-Dateien behalten ihre [Upstream-Lizenz](vendor/correctness-checks/LICENSE).

Die eingebettete Schrift Jost stammt aus @fontsource/jost 5.3.1 und steht unter der [SIL Open Font License](public/licenses/Jost-OFL.txt).
