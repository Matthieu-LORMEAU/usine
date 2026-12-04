#!/usr/bin/env bash
# Outgoing-traffic allowlist, applied as root on every container start. The AI can reach
# package registries, GitHub, Anthropic and a few docs sites, and nothing else: it can't send
# your code or secrets to an arbitrary server, even when running without permission prompts.
# A tool needs another domain? Add it below and run: sudo bash .devcontainer/init-firewall.sh
set -euo pipefail

domains=(
  api.anthropic.com statsig.com sentry.io claude.ai platform.claude.com
  registry.npmjs.org
  index.crates.io static.crates.io crates.io static.rust-lang.org
  objects.githubusercontent.com release-assets.githubusercontent.com raw.githubusercontent.com
  cdn.playwright.dev playwright.download.prss.microsoft.com
  deb.debian.org security.debian.org
  accounts.google.com oauth2.googleapis.com www.googleapis.com
  docs.rs angular.dev
  marketplace.visualstudio.com vscode.blob.core.windows.net update.code.visualstudio.com
)

iptables -F OUTPUT
ipset destroy allowed 2>/dev/null || true
ipset create allowed hash:net

curl -fsS --max-time 10 https://api.github.com/meta \
  | jq -r '(.web + .api + .git)[]' | grep -v ':' \
  | while read -r net; do ipset add allowed "$net" -exist; done
for domain in "${domains[@]}"; do
  ips=$(dig +short A "$domain" | grep -E '^[0-9.]+$' || true)
  [ -n "$ips" ] || { echo "warning: can't resolve $domain" >&2; continue; }
  for ip in $ips; do ipset add allowed "$ip" -exist; done
done

# CDNs keep changing addresses: a local dnsmasq adds every address it resolves for an allowed
# domain (subdomains included) to the set, so the allowlist follows them.
[ -f /etc/resolv.conf.docker ] || cp /etc/resolv.conf /etc/resolv.conf.docker
upstream=$(awk '/^nameserver/ {print $2; exit}' /etc/resolv.conf.docker)
{
  # cache-size=0: every answer passes through the ipset rule
  printf '%s\n' no-resolv "server=$upstream" listen-address=127.0.0.1 bind-interfaces cache-size=0
  printf 'ipset=/%s/allowed\n' "${domains[@]}"
} >/etc/dnsmasq-firewall.conf
pkill -x dnsmasq || true
dnsmasq --conf-file=/etc/dnsmasq-firewall.conf
echo "nameserver 127.0.0.1" >/etc/resolv.conf

# The container's own network (Postgres) — DNS goes to Docker's resolver on loopback.
local_net=$(ip -4 route | awk '!/default/ && /src/ {print $1; exit}')
iptables -A OUTPUT -o lo -j ACCEPT
iptables -A OUTPUT -m conntrack --ctstate ESTABLISHED,RELATED -j ACCEPT
iptables -A OUTPUT -d "$local_net" -j ACCEPT
iptables -A OUTPUT -d "$upstream" -p udp --dport 53 -j ACCEPT # dnsmasq's upstream
iptables -A OUTPUT -d "$upstream" -p tcp --dport 53 -j ACCEPT
iptables -A OUTPUT -m set --match-set allowed dst -j ACCEPT
iptables -A OUTPUT -j REJECT --reject-with icmp-admin-prohibited
if command -v ip6tables >/dev/null && ip6tables -L OUTPUT >/dev/null 2>&1; then
  ip6tables -F OUTPUT
  ip6tables -A OUTPUT -o lo -j ACCEPT
  ip6tables -A OUTPUT -j REJECT
fi

if curl -sS --max-time 5 -o /dev/null https://example.com 2>/dev/null; then
  echo "firewall check FAILED: example.com is reachable" >&2
  exit 1
fi
curl -sS --max-time 5 -o /dev/null https://registry.npmjs.org || echo "warning: npm registry unreachable" >&2
echo "firewall on: outgoing traffic limited to the allowlist"
