# Recovery R2 — fixed functional task register (CONT1049)

Denominator remains 8, not a certificate count. Scope is trusted local Directory, Plain Single-file and AES Single-file; dependency-closed expired prefix and retained suffix, canonical typed effects and local GC. Volatile is not a durable recovery profile. Arbitrary external-copy destruction, privileged hostile administrator, and bare-metal power failure are not extra local gates. No legacy compatibility fallback.

| Task | Status | Acceptance / current evidence |
|---|---|---|
| R2.1 Retention semantics | PASS (bounded) | Exact expired prefix/retained suffix, future expiry refusal, exact retry maps, dependency preimages. |
| R2.2 Source authority | PASS (bounded) | Pinned original source in three profiles; first ordinary checkpoint/GC preserves source for explicitly finite RelationData. |
| R2.3 Boundary reconstruction | PASS (bounded) | 12 ordinary B1 scenarios; exact committed physical digest, canonical high-water mark, native Γ/Anti, retained lineage. |
| R2.4 Atomic publication | PASS (bounded) | Six pure RelationData cuts on all three durable profiles, staged normalized CPH1 through existing native writer, candidate forgery refusal. |
| R2.5 Semantic continuity | PASS (bounded) | Six retained inverse cases, exact B1/Γ, two opens, post-inverse checkpoint/GC and cold idempotent retry. |
| R2.6 Lifecycle continuity | PASS (bounded) | CONT1048 repeat/first cut, new WAL, migration and normal rotations; CONT1049 exact portable relation backup, immediate post-cut and post-checkpoint/WAL continuation (6+6 profile/Γ cases), next expiry cut in independent copy, cold retry, public Plain/AES backup/verify/restore after original deletion. Former cont614 regression fixed; final broad Plan PASS. |
| R2.7 Retirement & GC | PASS (bounded) | Expired retry keys tombstoned, retained exact descriptor/authority preserved, normalized archive contains only retained suffix after repeat cut. Six direct remote-pin denial cases; bytes unchanged, two cold reopens. |
| R2.8 Crash recovery | PASS (bounded) | 28 new actual SIGKILLs (Plain/AES × two Γ variants × seven boundaries), exact old/new head/CPH1/ledger, GC, inverse and cold retry; prior Directory Γ/Anti and mixed Plan/Forest/Bag crash evidence inherited. Final Directory 42: PASS — 1 passed, 0 failed, 0 ignored, 1058 filtered; 4.89s. |

**Current: 8/8 (bounded functional acceptance). Recovery 2/2; main operational gates 5/7.** Historical CONT1047 frontier counterexample resolved by mandatory canonical B1 frontier; CONT1048 cont614 backup regression and immediate Directory post-cut backup refusal resolved by exact portable archive normalization/copy, existing native publisher and cold verification. No unsupported arbitrary migration/replication/external-freshness backup claim. All original eight tasks retained. See CONT1048/1049 reports and exact test logs.
