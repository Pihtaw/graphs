#!/usr/bin/env bash
# Загрузка открытых технических данных и построение графов в data/graphs_infra.
# Только публичные данные об инфраструктуре: метаданные AS, IP-диапазоны, фиды угроз, пакеты Ubuntu.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"; D="$ROOT/data/infra"; mkdir -p "$D/firehol" "$ROOT/data/graphs_infra"; cd "$D"
GH=https://raw.githubusercontent.com
[ -s as.json ] || curl -fsSL -o as.json $GH/ipverse/as-metadata/master/as.json
[ -s origin-asn-ipv4.csv ] || curl -fsSL -o origin-asn-ipv4.csv $GH/sapics/ip-location-db/main/origin-asn/origin-asn-ipv4.csv
for c in main universe; do
  [ -s Packages-$c ] || { curl -fsSL -o Packages-$c.xz http://archive.ubuntu.com/ubuntu/dists/noble/$c/binary-amd64/Packages.xz && xz -df Packages-$c.xz; }
done
while read -r f; do [ -s "firehol/$f" ] || curl -fsSL -o "firehol/$f" "$GH/firehol/blocklist-ipsets/master/$f" || echo "нет $f"; done < "$ROOT/tools/firehol_feeds.txt"
cd "$ROOT"; ./src/infra_edges data/infra
G="as-transit inventory-DE inventory-NL inventory-BR threat-intel ubuntu-deps"
for g in $G; do ./src/infra_graph build data/infra/edges/$g.edges data/graphs_infra/$g; done
for g in $G; do ./src/infra_graph report data/graphs_infra/$g.graph data/graphs_infra/$g.types $g; done > results/infra_redundancy.txt
echo "Готово: data/graphs_infra, results/infra_redundancy.txt"
