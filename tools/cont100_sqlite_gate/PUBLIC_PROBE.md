# CONT1050 public correctness probe (not the SQLite acceptance gate)

The Rust example calls `cfmd::Database`, `Context<Model>`, and the ordinary durable object API. The reference is SQLite's C API, a primary-key table, and a receipt table updated within the same transaction. Both use a fresh local plaintext file, one writer, deterministic integer keys/values, seed batches of at most 128, one point read and three single-row transactions per cycle. The update value is deterministic and the inserted temporary row is deleted in the same cycle. Receipt ordinals are compared relative to the engine's initial revision. After closing and reopening each DB, compare *all* rows, point results and receipt ordinals. Timing scopes include API prepare/context setup and full commit. SQLite uses `journal_mode=WAL`, `synchronous=FULL`, and disabled automatic checkpoints. Its configuration and compilation options are emitted by the executable. Reopen is process-local with no explicit OS cache eviction. The CFMD build below is an example of a release measurement command; the CONT1050 executed smoke used the dev profile.

```sh
export CARGO_TARGET_DIR=/tmp/cfmd-public-target
cargo build --offline --locked --release -j2 -p cfmd --example cont1050_public_sqlite_probe
cc -O3 -Wall -Wextra -Werror tools/cont100_sqlite_gate/sqlite_public_probe.c -lsqlite3 -o /tmp/sqlite_public_probe
python tools/cont100_sqlite_gate/public_probe_abba.py \
  "$CARGO_TARGET_DIR/release/examples/cont1050_public_sqlite_probe" \
  /tmp/sqlite_public_probe /tmp/public-probe.csv --size 16 --cycles 3 --pairs 2
```

This entrypoint is deliberately **not** a frozen B00 workload nor sufficient for B01/B02 acceptance. SQLite's receipt table does not reproduce the full inverse/causal history contract, exact watches, typed constraints/ownership, Γ/Bag behavior or retained historical reads. Add paired reference semantics as appropriate before claiming a ratio for those classes; if a comparison is narrower than CFMD's guarantees, label it accordingly. No disabled CFMD durability to improve the ratio. Both engines must pass output and error oracles before any sample is accepted. Freeze mandatory workload sizes/distributions, batching, steady/burst and cold/warm, indexes, retained data and transaction semantics, comparison fairness, environment, repeated run statistics and the per-scenario threshold in B00–B12. Keep failed scenarios visible; do not promote B from a debug smoke or averages that hide a failing required case.
