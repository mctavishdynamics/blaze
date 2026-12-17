#!/usr/bin/env bash
# Build each program with cargo (rustc) and with the given Blaze, run both, and diff stdout.
set -u
blaze=${1:?usage: run.sh <blaze-binary>}
here=$(cd "$(dirname "$0")" && pwd); out=$(mktemp -d); fail=0
for p in canon libcabi stdmix bswap rans narrow mutex; do
  (cd "$here/$p" && cargo run -q --release 2>/dev/null >"$out/$p.rustc")
  (cd "$here/$p" && "$blaze" build --aot-experimental --bin "$p" -o "$out/$p.blaze" >"$out/$p.build.log" 2>&1) \
    || { echo "FAIL $p (blaze build, see $out/$p.build.log)"; fail=1; continue; }
  (cd "$here/$p" && timeout 60 "$out/$p.blaze" >"$out/$p.blz" 2>&1)
  if diff -u "$out/$p.rustc" "$out/$p.blz" >"$out/$p.diff"; then echo "ok   $p"; else echo "FAIL $p (see $out/$p.diff)"; fail=1; fi
done
for p in stdmix bswap rans narrow mutex; do diff -q "$here/$p/expected.txt" "$out/$p.rustc" >/dev/null || echo "note: rustc $p differs from expected.txt (toolchain change?)"; done
exit $fail
