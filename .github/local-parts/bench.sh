#!/bin/bash
# bench.sh default|functions|blocks : the last two only move the machine code (alignment of functions to 64, of blocks to 32 bytes)
# Decoder::serialize: instructions per row (callgrind) and time per row, all binaries in one job, random order
set -eu
case ${1:-default} in
  functions) export RUSTFLAGS="-Cllvm-args=-align-all-functions=6";;
  blocks) export RUSTFLAGS="-Cllvm-args=-align-all-nofallthru-blocks=5";;
esac
echo "code placement: ${1:-default}, RUSTFLAGS=${RUSTFLAGS:-}"
here=$(cd "$(dirname "$0")" && pwd); mkdir -p /tmp/bin; lscpu | grep 'Model name'; rustc --version; valgrind --version
for side in main branch no-inline; do
  bash "$here/side.sh" $side; (cd "$here/bench" && cargo build -q --release --locked); cp "$CARGO_TARGET_DIR/release/bench" /tmp/bin/$side
done
cp /tmp/bin/main /tmp/bin/main-copy; sha256sum /tmp/bin/*
if [ -z "${2:-}" ]; then
echo "== instructions per row (3 rounds minus 1 round, 20,000 rows each)"
count() { CASE=$1 ROUNDS=$2 valgrind --tool=callgrind --callgrind-out-file=/dev/null /tmp/bin/$3 2>&1 | awk '/Collected/{print $NF}'; }
for c in struct_1_field struct_6_fields nested_7_structs map_1_entry map_6_json_value plain_i64; do
  l="RESULT instructions $c:"
  for v in main branch no-inline; do l="$l $v $(( ($(count $c 3 $v) - $(count $c 1 $v)) / 2 / 20000 ))"; done
  echo "$l"
done
fi
echo "== time per row"
for i in $(seq 25); do for v in $(printf 'main\nmain-copy\nbranch\nno-inline\n' | shuf); do ROUNDS=30 /tmp/bin/$v | sed "s/^/$v $i /"; done; done > /tmp/times.txt
python3 - <<'P'
import collections, statistics as s
d = collections.defaultdict(lambda: collections.defaultdict(list))
for l in open("/tmp/times.txt"):
    v, i, name, fastest, _ = l.split()
    d[name][v].append(float(fastest))
for name, x in d.items():
    m = s.median(x["main"])
    print(f"RESULT time {name}: main {m:.1f} ns (runs {min(x['main']):.1f} to {max(x['main']):.1f}, n={len(x['main'])})",
          *[f"{v} {s.median(x[v]):.1f} ns ({100 * (s.median(x[v]) / m - 1):+.1f}%)" for v in ("main-copy", "branch", "no-inline")], sep=", ")
P
