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

`canon` and `libcabi` print host-dependent lines (the working directory), so `run.sh` compares them
against a fresh rustc build; `stdmix/expected.txt` is a fixed digest list.
