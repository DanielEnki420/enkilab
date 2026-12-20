<p align="center">
  <img src="public/social-card.jpg" alt="EnkiLab · Independent Engineering & Open Source" width="760">
</p>

# EnkiLab

I’m Daniel. A Raspberry Pi 5 in my living room is where many of these projects start. I build tools I need myself and publish the ones that might be useful to someone else. EnkiLab is where I keep them together. It also brings in projects from outside my homelab, from nutrient calculators to a real-time strategy game.

**Deutsch** · Viele meiner Werkzeuge entstehen auf einem Raspberry Pi 5 in meinem Wohnzimmer. Auf EnkiLab sammle ich, was ich selbst nutze und was auch anderen helfen kann. Der Katalog ist auf Deutsch und Englisch verfügbar.

## A few projects

| Project | What it does |
| --- | --- |
| [Decolab](https://github.com/DanielEnki420/decolab) | Runs a homelab on a Raspberry Pi 5 and tries restoring selected service backups at night. |
| [Ferrum Nova](https://danielenki420.github.io/ferrum-nova/) | A browser strategy game built with Rust and Bevy. Build a base, harvest resources and command your units. |
| [DWC Grower Edition](https://danielenki420.github.io/dwc-grower-edition/) | An offline nutrient calculator and grow diary for Deep Water Culture. |
| [Correctness Checks](https://github.com/DanielEnki420/correctness-checks) | Monitoring templates that check what a service actually does. For example, a readable backup archive still fails if the database is missing. |

## Run the site locally

With Node 22.23.4 and npm:

```sh
npm ci
npm run dev
```

Open [the German catalogue](http://127.0.0.1:4321/) or [the English catalogue](http://127.0.0.1:4321/en/). Astro generates a static site in `dist/`. The Rust validator checks the generated files separately.

```sh
npm run build
cargo run --locked -- dist dist
```

## Verification and release

Run `scripts/quality.sh` from the repository root. It needs Rust 1.100.1 with Clippy and rustfmt, Node/npm, Bash, Git, curl, Python 3, GNU timeout, OSV-Scanner 2.7.1 and Gitleaks 8.30.1. Registry and OSV access and local TCP ports are required. The scanner installer under `scripts/` targets the Linux x86-64 runner.

- [Architecture and operations](docs/architecture.md) covers the project data, pinned Correctness Checks code, and manual Pages deployment.
- [Verification record](docs/verification.md) records the checks that ran and their limits.
- [Security audit and fixes](docs/security-audit.md) describes the separation between build, post-deployment checks and Kuma reporting.
- [Repository guidelines](AGENTS.md) defines the required quality gates and publication approvals.
- [Security policy](SECURITY.md) explains how to report vulnerabilities and how `/security.txt` is kept current.

The repository hosts the source. Website publication on enkilab.eu requires a separate, approved GitHub Pages run.

## License

EnkiLab source code is under the [MIT License](LICENSE). The original Enki emblem, its variants and the OLIVERA logo are excluded from that license. The vendored Correctness Checks files retain their [upstream MIT license](vendor/correctness-checks/LICENSE).

Jost from @fontsource/jost 5.3.1 and Poiret One from @fontsource/poiret-one 5.3.1 are distributed under their respective SIL Open Font Licenses. [Jost](public/licenses/Jost-OFL.txt) · [Poiret One](public/licenses/Poiret-One-OFL.txt)
