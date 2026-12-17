# x86-64 differential programs

Pure-Rust programs whose stdout must be identical when built by rustc (cargo) and by Blaze for
`x86_64-unknown-linux-gnu`. Each one guards an x86-64 wrong-code or wrong-binding bug found while
bootstrapping Blaze natively on x86-64 Linux.

    ./run.sh <blaze-binary>

| program | guards |
|---------|--------|
| canon   | ELF symbol versions: unversioned imports bound to the oldest glibc version (`realpath@GLIBC_2.2.5` -> EINVAL) |
| libcabi | same, across std paths that reach multi-version glibc names (affinity, spawn, fmod, threads, condvar) |
| stdmix  | broad codegen: integer/i128/float ops, formatting, collections, sorting, strings, slices, unwinding |
| bswap   | 16-bit `Bswap` lowered as `ror r32, 8` (`u16::swap_bytes(0x1234) == 0x0012`); fixed upstream in 537a53bb3 |
| rans    | blaze-cas rANS codec round trip (broken by the bswap bug: a self-built blaze could not reopen its store) |
| narrow  | every 8/16/32-bit integer op, one digest per op, so a mismatch names the op |
| mutex   | atomics (swap/cas/fetch_*), guard drops, contended mutex, condvar wait with a watchdog |

`canon` and `libcabi` print host-dependent lines (the working directory), so `run.sh` compares them
against a fresh rustc build; the others carry `expected.txt` (rustc nightly-2026-10-27 output) as a cross-check. `rans` needs a
nightly rustc (`allocator_api`).
