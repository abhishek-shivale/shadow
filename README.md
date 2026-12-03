# Shadow

A production-grade distributed KV store in Rust with Raft consensus. Custom LSM-tree storage, MVCC transactions, linearizable reads, and chaos testing.

## Roadmap

Each feature builds on the ones before it. Work top to bottom, one row at a time. A row is done when its **Done when** check passes.

**Status:** ⬜ Not started · 🟡 In progress · ✅ Done

### Phase 0: Foundations

| # | Feature | Depends on | Done when | Status |
|---|---------|------------|-----------|--------|
| 0.1 | In-memory KV: `get` / `put` / `delete` on a `HashMap` | — | Unit tests cover all three operations | ✅ |
| 0.2 | Error type (`thiserror`) and `Result`-based API | 0.1 | No `unwrap()` outside tests | ✅ |
| 0.3 | Byte keys and values (`Vec<u8>` / `Bytes`) instead of `String` | 0.1 | Binary keys round-trip in tests | ⬜ |
| 0.4 | Simple REPL / CLI client (`put k v`, `get k`, `del k`) | 0.1 | Can use the store by hand from a terminal | ⬜ |

### Phase 1: Storage engine (single node LSM-tree)

| # | Feature | Depends on | Done when | Status |
|---|---------|------------|-----------|--------|
| 1.1 | Write-ahead log (WAL) with CRC32 per record | 0.3 | Kill the process, restart, all writes are back | ⬜ |
| 1.2 | Sorted MemTable (`BTreeMap` first, skiplist later) | 1.1 | Range scans return keys in order | ⬜ |
| 1.3 | Tombstones for deletes | 1.2 | Deleted keys stay deleted after restart | ⬜ |
| 1.4 | SSTable format: data blocks, index block, footer | 1.2 | MemTable flushes to an SSTable at a size threshold | ⬜ |
| 1.4b | Background flush thread (immutable MemTable + new active MemTable) | 1.4 | Writes keep going while a MemTable flushes to disk | ⬜ |
| 1.5 | Read path: MemTable → newest SSTable → oldest | 1.4 | Reads are correct across memtable + many SSTables | ⬜ |
| 1.6 | Bloom filter per SSTable | 1.4 | Missing-key lookups skip most SSTables (measure it) | ⬜ |
| 1.7 | Manifest file: tracks live SSTables and levels | 1.4 | Restart reloads the exact set of SSTables | ⬜ |
| 1.8 | WAL truncation after flush | 1.4, 1.7 | WAL does not grow forever | ⬜ |
| 1.9 | Leveled compaction (L0 → L1 → …) | 1.7 | Old versions and tombstones are dropped; read amplification stays bounded | ⬜ |
| 1.9b | Background compaction thread | 1.9, 1.4b | Compaction runs without blocking reads or writes | ⬜ |
| 1.10 | Iterators and range scans (merge iterator) | 1.5 | `scan(start, end)` works across all levels | ⬜ |
| 1.11 | Crash-recovery tests (kill at random points) | 1.1–1.9 | Fuzz test never loses an acknowledged write | ⬜ |
| 1.12 | Concurrent reads: `Arc<RwLock<…>>` or a lock-free skiplist MemTable (`crossbeam-skiplist`) | 1.5, 1.4b | Multi-threaded stress test: many readers + one writer, no data races or wrong reads | ⬜ |

### Phase 2: MVCC (single node)

| # | Feature | Depends on | Done when | Status |
|---|---------|------------|-----------|--------|
| 2.1 | Versioned keys: encode `(key, version)` in the LSM | 1.10 | Multiple versions of a key stored side by side | ⬜ |
| 2.2 | Point-in-time reads (`get_at(key, version)`) | 2.1 | Reads at an old version return the old value | ⬜ |
| 2.3 | Snapshot isolation for readers | 2.2 | A long read sees a stable view while writes continue | ⬜ |
| 2.4 | OCC transactions: read set, write set, validate on commit | 2.3 | Conflicting transactions abort; tests cover lost-update and write-skew cases | ⬜ |
| 2.5 | TTL / key expiry | 2.1 | Expired keys disappear from reads | ⬜ |
| 2.6 | MVCC garbage collection (compact old versions) | 2.1, 1.9 | Versions below the compaction point are removed | ⬜ |

### Phase 3: Network API (single node)

| # | Feature | Depends on | Done when | Status |
|---|---------|------------|-----------|--------|
| 3.1 | gRPC service with `tonic` (Put / Get / Delete / Range / Txn) | 2.4 | CLI client talks to the server over the network | ⬜ |
| 3.2 | Async runtime (`tokio`) and graceful shutdown | 3.1 | Ctrl-C flushes and exits cleanly | ⬜ |
| 3.3 | Structured JSON logging (`tracing`) | 3.1 | Every request logs with a request ID | ⬜ |

### Phase 4: Raft core

| # | Feature | Depends on | Done when | Status |
|---|---------|------------|-----------|--------|
| 4.1 | Raft as a pure state machine (no I/O; messages in, messages out) | — | Unit tests drive it with fake messages and ticks | ⬜ |
| 4.2 | In-process cluster harness (simulated network, controllable clock) | 4.1 | Can run a 3-node cluster inside one test | ⬜ |
| 4.3 | Leader election (terms, votes, randomized timeouts) | 4.2 | Exactly one leader per term in 1000 randomized runs | ⬜ |
| 4.4 | Pre-vote | 4.3 | A partitioned node rejoining does not bump the term | ⬜ |
| 4.5 | Log replication (AppendEntries, consistency check, backtracking) | 4.3 | Followers' logs match the leader's | ⬜ |
| 4.6 | Commit via quorum and apply to the MVCC store | 4.5, 2.4 | A write is visible on all nodes after commit | ⬜ |
| 4.7 | Persistent Raft state (term, vote, log) on disk | 4.5, 1.1 | Full cluster restart keeps all committed data | ⬜ |
| 4.8 | Real network transport over gRPC | 4.6, 3.1 | 3 separate processes form a cluster | ⬜ |
| 4.9 | Client routing: followers redirect / forward to the leader | 4.8 | Client can connect to any node | ⬜ |

### Phase 5: Raft advanced

| # | Feature | Depends on | Done when | Status |
|---|---------|------------|-----------|--------|
| 5.1 | Snapshots with CRC32 verification | 4.7 | Snapshot of the state machine can be saved and loaded | ⬜ |
| 5.2 | Log compaction (drop entries covered by a snapshot) | 5.1 | Raft log size stays bounded | ⬜ |
| 5.3 | InstallSnapshot for lagging followers | 5.2 | A follower far behind catches up via snapshot | ⬜ |
| 5.4 | Linearizable reads (ReadIndex with heartbeat quorum) | 4.6 | A deposed leader never serves stale reads | ⬜ |
| 5.5 | Leadership transfer (TimeoutNow, block proposals during transfer) | 4.6 | Leadership moves to a chosen node with no lost writes | ⬜ |
| 5.6 | Membership changes with joint consensus (C_old,new → C_new) | 4.6 | Add/remove nodes while the cluster serves traffic | ⬜ |

### Phase 6: Cluster features

| # | Feature | Depends on | Done when | Status |
|---|---------|------------|-----------|--------|
| 6.1 | Watch API (gRPC bidirectional streaming) | 4.6, 2.1 | Clients get every change to a key or prefix in order | ⬜ |
| 6.2 | Leases: grant / keepalive / revoke with auto-expiry | 4.6 | Keys attached to an expired lease are deleted | ⬜ |
| 6.3 | Distributed locks (keys attached to leases) | 6.2, 6.1 | Only one client holds a lock; it is released when the holder dies | ⬜ |
| 6.4 | Admin API: add/remove node, transfer leadership, drain node | 5.5, 5.6 | Each admin action works from the CLI | ⬜ |
| 6.5 | Admin API: trigger compaction, backup / restore | 5.1, 1.9 | Restore a backup into a fresh cluster | ⬜ |

### Phase 7: Observability

| # | Feature | Depends on | Done when | Status |
|---|---------|------------|-----------|--------|
| 7.1 | Prometheus metrics (Raft, storage, gRPC) | 4.8 | `/metrics` exposes the key counters and histograms | ⬜ |
| 7.2 | `/health` and `/ready` endpoints | 4.8 | `/ready` is false until the node has caught up | ⬜ |

### Phase 8: Chaos testing

| # | Feature | Depends on | Done when | Status |
|---|---------|------------|-----------|--------|
| 8.1 | Network partition injection (drop, delay, reorder messages) | 4.2 | Cluster stays safe and recovers after the partition heals | ⬜ |
| 8.2 | Disk failure simulation (failed fsync, torn writes, corruption) | 1.11 | Corruption is detected by CRC, never served | ⬜ |
| 8.3 | Clock skew | 4.2, 6.2 | Leases and reads stay correct with skewed clocks | ⬜ |
| 8.4 | Linearizability checker (Jepsen / Porcupine-style history check) | 5.4 | Randomized client histories pass the checker | ⬜ |
| 8.5 | Long-running chaos soak test | 8.1–8.4 | Hours of random faults with zero safety violations | ⬜ |
