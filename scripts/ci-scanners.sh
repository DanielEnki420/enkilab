#!/usr/bin/env bash
# Install fixed Linux x86_64 release binaries only inside this Actions job.
set -euo pipefail
bin="$RUNNER_TEMP/enkilab-tools"
mkdir -p "$bin"
cd "$bin"
download() { curl --fail --silent --show-error --location --proto '=https' --max-time 90 "$1" -o "$2"; }
download https://github.com/google/osv-scanner/releases/download/v2.7.1/osv-scanner_linux_amd64 osv-scanner
echo 'fb7dab19a8bd9bbe5c3189f09d4b7ee1820c9553a23bac202648a56efd2f6ee8  osv-scanner' | sha256sum -c -
chmod +x osv-scanner
download https://github.com/gitleaks/gitleaks/releases/download/v8.30.1/gitleaks_8.30.1_linux_x64.tar.gz gitleaks.tar.gz
echo '551f6fc83ea457d62a0d98237cbad105af8d557003051f41f3e7ca7b3f2470eb  gitleaks.tar.gz' | sha256sum -c -
tar -xzf gitleaks.tar.gz gitleaks
echo "$bin" >> "$GITHUB_PATH"
