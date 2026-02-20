# ShardLake Toolkit – Milestones

## Overview

| Milestone | Title | Timeline | Budget | Status |
|-----------|-------|----------|--------|--------|
| **M1** | Core PoC – Sharded Streamer + AI Query Optimizer | Feb 2026 | Pre-grant | ✅ Complete |
| **M2** | Live NEAR Lake Integration + Persistence | Mar 2026 | $15,000 | 🔲 Planned |
| **M3** | Production Hardening + AI-Agent SDK | Apr–May 2026 | $30,000 | 🔲 Planned |

**Total requested:** $45,000

---

## M1 – Core PoC (February 2026) ✅

**Goal:** Demonstrate shard-filtered streaming and AI query optimizer
working end-to-end on demo data.

### Deliverables

| # | Deliverable | Status |
|---|-------------|--------|
| M1.1 | `ShardedStreamer` – shard-filtered NEAR Lake wrapper with demo data generator | ✅ Done |
| M1.2 | `QueryOptimizer` – inverted index + bloom filter for method/event/intent queries | ✅ Done |
| M1.3 | CLI binary (`shardlake run`) with benchmarking output | ✅ Done |
| M1.4 | Conversion layer: `StreamerMessage` → `ShardBlock` with shard filtering | ✅ Done |
| M1.5 | Unit tests (6 passing) + doc tests | ✅ Done |
| M1.6 | Examples: `sharded_archival_streamer` and `ai_query_demo` | ✅ Done |
| M1.7 | CI pipeline (GitHub Actions: check, clippy, fmt, test, build, demo) | ✅ Done |
| M1.8 | Docker image (multi-stage build) | ✅ Done |
| M1.9 | Documentation: README, usage guide, benchmark results | ✅ Done |
| M1.10 | MIT license, clean repo structure, public submission ready | ✅ Done |

### Key Metrics (M1)

- **Test suite:** 7/7 passing (6 unit + 1 doc test)
- **Build time:** ~6 min release (from scratch)
- **Demo throughput:** 2 000 blocks indexed in <15 ms
- **Query speed:** Sub-5ms for indexed lookups on 2 000 blocks
- **Shard filtering:** Correctly excludes non-selected shards

**Exit criteria:** `cargo test` passes, `shardlake run` prints benchmark
table, repo is public and ready for review.

---

## M2 – Live NEAR Lake Integration + Persistence (March 2026)

**Goal:** Connect to real NEAR Lake S3 (testnet), ingest live blocks,
and validate performance numbers.

### Deliverables

| # | Deliverable | Description |
|---|-------------|-------------|
| M2.1 | **Live S3 streaming** | Connect to NEAR Lake S3 (testnet + mainnet) with AWS credentials |
| M2.2 | **RocksDB persistence** | On-disk storage for indexed data (survive restarts) |
| M2.3 | **Real-data benchmarks** | Performance numbers against actual NEAR testnet blocks (1M+) |
| M2.4 | **Backfill mode** | Stream historical data from arbitrary start height |
| M2.5 | **Multi-threaded indexing** | Use Rayon for parallel index builds |
| M2.6 | **Configurable S3 endpoint** | Support custom S3-compatible endpoints & credentials |
| M2.7 | **Prometheus metrics** | Expose indexing throughput, query latency, memory usage |
| M2.8 | **Integration tests** | End-to-end tests with real NEAR Lake data snapshots |

### Success Criteria

- Successfully stream 1 M testnet blocks with shard filtering
- Query latency < 10 ms for common patterns at 100k block scale
- Persistent index survives process restart
- Benchmarks published and validated

**Exit criteria:** Successfully stream 1 M testnet blocks, query results
match a reference indexer, benchmarks published.

---

## M3 – Production Hardening + AI-Agent SDK (April–May 2026)

**Goal:** Make the toolkit production-ready and ship an SDK for AI
agents to query NEAR data.

### Deliverables

| # | Deliverable | Description |
|---|-------------|-------------|
| M3.1 | **gRPC / REST query API** | Network API server for remote querying |
| M3.2 | **AI-Agent SDK** | Rust + Python bindings (PyO3) for AI agent integration |
| M3.3 | **Natural-language query** | LLM-powered query interface for plain-English questions |
| M3.4 | **Real-time WebSocket feed** | Push new matches to subscribed AI agents |
| M3.5 | **Cross-shard receipt tracing** | Multi-shard join queries for cross-contract calls |
| M3.6 | **Mainnet validation** | Full pipeline tested on NEAR mainnet |
| M3.7 | **Helm chart** | Kubernetes deployment for production |
| M3.8 | **Security audit & fuzz testing** | Ensure robustness and safety |
| M3.9 | **Published crate** | crates.io publication |
| M3.10 | **Community launch** | Blog post, NEAR forum announcement, demo video |

### Success Criteria

- AI agent can query "find all swap intents in the last 1 000 blocks" in < 50 ms
- WebSocket feed delivers matches within 2 seconds of block finality
- Helm chart deploys successfully on standard k8s cluster
- At least 3 external contributors or users within 30 days of launch

**Exit criteria:** Toolkit deployed on testnet & mainnet, SDK used by
≥ 1 AI-agent project, crate published, documentation complete.

---

## Timeline Overview

```
Feb 2026          Mar 2026           Apr 2026          May 2026
  │                 │                  │                 │
  ├── M1 PoC ──────┤                  │                 │
  │   (this repo)   ├── M2 Live ──────┤                 │
  │                 │   Integration    ├── M3 Production─┤
  │                 │                  │   & AI SDK      │
  ▼                 ▼                  ▼                 ▼
```

---

## Risk Mitigation

| Risk | Mitigation |
|------|------------|
| NEAR Lake S3 schema changes | Pin `near-lake-framework` version; monitor upstream releases |
| Large dataset memory pressure | RocksDB persistence (M2) + streaming writes |
| AI intent format not standardised | Flexible regex-based matching; contribute to NEP process |
| Low adoption | Early community engagement; solve real indexer pain points |

---

## Budget Alignment

| Milestone | Duration | Estimated cost |
|-----------|----------|----------------|
| M1 | 4 weeks | Pre-grant (self-funded) |
| M2 | 4 weeks | $15,000 |
| M3 | 8 weeks | $30,000 |
| **Total** | **16 weeks** | **$45,000** |
