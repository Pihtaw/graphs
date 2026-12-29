#!/usr/bin/env bash
# Сравнение METIS / KaHIP-ECOSOCIAL / KaHIP-ECO без сжатия и со сжатием на графах инфраструктуры.
# k из {2,8,32,128} при весе порции s = 0.25*0.03*n/k >= 2; по 3 seed.
set -uo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"; G="$ROOT/data/graphs_infra"; OUT="$ROOT/results/infra_main.csv"; cd "$ROOT"
[ -s "$OUT" ] || ./src/bench --header 1 > "$OUT"
for name in inventory-NL inventory-DE inventory-BR ubuntu-deps as-transit threat-intel; do
  n=$(head -1 "$G/$name.graph" | awk '{print $1}')
  seeds=3; ks=""
  for k in 2 8 32 128; do [ $((n * 3 / 400 / k)) -ge 2 ] && ks="$ks $k"; done
  for k in $ks; do for p in metis kesoc keco; do
    grep -q "^$name,$k,$p," "$OUT" && continue
    echo "$(date +%T) $name k=$k $p" >&2
    ./src/bench "$G/$name.graph" --name "$name" --k "$k" --part "$p" --seeds "$seeds" --sigma 0.25 >> "$OUT"
  done; done
done
echo DONE >&2
