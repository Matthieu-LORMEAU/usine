#!/usr/bin/env bash
set -euo pipefail
# Named volumes are created root-owned; the vscode user must own them.
sudo chown -R "$(id -u):$(id -g)" backend/target ~/.claude
sudo apt-get update -qq
sudo apt-get install -y -qq --no-install-recommends jq iptables ipset dnsutils >/dev/null
# Pinned installer version, not a moving branch.
curl -L --proto '=https' --tlsv1.2 -sSf \
  https://raw.githubusercontent.com/cargo-bins/cargo-binstall/v1.29.0/install-from-binstall-release.sh | bash
cargo binstall -y --locked just cargo-nextest cargo-llvm-cov cargo-deny cargo-machete cargo-mutants sqlx-cli
npm install -g squawk-cli
(cd frontend && npm ci)
(cd e2e && npm ci && npx playwright install --with-deps chromium)
just migrate
