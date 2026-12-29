#!/usr/bin/env bash
# Собирает METIS 5.2 (с GKlib) и KaHIP 3 (без MPI) в ./ext. Систему не трогает.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"; EXT="$ROOT/ext"; mkdir -p "$EXT"; cd "$EXT"; J=$(nproc)
[ -d GKlib ] || git clone --depth 1 https://github.com/KarypisLab/GKlib.git
[ -d METIS ] || git clone --depth 1 https://github.com/KarypisLab/METIS.git
[ -d KaHIP ] || git clone --depth 1 https://github.com/KaHIP/KaHIP.git
(cd GKlib && make config prefix="$EXT/local" openmp=set >/dev/null && make -j"$J" install >/dev/null)
(cd METIS && sed -i 's/^\(#define IDXTYPEWIDTH\).*/\1 32/' include/metis.h \
   && make config shared=1 gklib_path="$EXT/local" prefix="$EXT/local" >/dev/null && make -j"$J" install >/dev/null)
mkdir -p KaHIP/build && (cd KaHIP/build && cmake .. -DCMAKE_BUILD_TYPE=Release -DNOMPI=ON -DPARHIP=OFF \
   -DCMAKE_CXX_FLAGS="-I$EXT/local/include" -DCMAKE_C_FLAGS="-I$EXT/local/include" >/dev/null && make -j"$J" kahip >/dev/null)
echo "Готово: зависимости в $EXT"
