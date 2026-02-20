# ShardLake Toolkit – Usage Guide

## Prerequisites

| Requirement | Version |
|-------------|---------|
| Rust        | ≥ 1.86  |
| Cargo       | ≥ 1.86  |
| Docker (optional) | ≥ 24 |

## Installation

### From source (recommended for PoC)

```bash
git clone https://github.com/Fosurero/ShardLake-Toolkit.git
cd ShardLake-Toolkit
cargo build --release
```

### Via cargo install

```bash
cargo install --git https://github.com/Fosurero/ShardLake-Toolkit.git
```

The binary `shardlake` will be placed in `~/.cargo/bin/`.

---

## CLI Reference

### `shardlake run`

Stream blocks from NEAR Lake (or demo data), filter by shard, run the
AI query optimizer, and print a summary.

```
USAGE:
    shardlake run [OPTIONS]

OPTIONS:
    --network <NETWORK>        "testnet" or "mainnet"       [default: testnet]
    --start-block <HEIGHT>     First block height            [default: 100000000]
    --shards <IDS>             Comma-separated shard IDs     [default: 0,3]
    --query <PATTERN>          Search pattern                [default: intent]
    --num-blocks <N>           Demo blocks per shard         [default: 1000]
```

### Examples

**Basic demo – AI intent query across shards 0 and 3:**

```bash
shardlake run --network testnet --start-block 100000000 --shards 0,3 --query "intent"
```

**Token transfer query with more blocks:**

```bash
shardlake run --query "ft_transfer" --num-blocks 5000
```

**Regex query – transfers OR mints:**

```bash
shardlake run --query "ft_transfer|nft_mint" --shards 0,1,2,3
```

---

## Library Usage

### Shard-filtered streaming

```rust
use shardlake_toolkit::streamer::ShardedStreamer;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let streamer = ShardedStreamer::new("testnet", 100_000_000, vec![0, 3]);

    // Demo mode (no AWS credentials required)
    let (blocks, elapsed) = streamer.stream_demo(1_000);
    println!("Got {} blocks in {:?}", blocks.len(), elapsed);

    // Real NEAR Lake mode (requires AWS credentials):
    // let lake_config = streamer.build_lake_config()?;
    // let (handle, rx) = near_lake_framework::streamer(lake_config);
    // while let Some(msg) = rx.recv().await { ... }

    Ok(())
}
```

### AI Query Optimizer

```rust
use shardlake_toolkit::optimizer::QueryOptimizer;
use shardlake_toolkit::streamer::ShardedStreamer;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let streamer = ShardedStreamer::new("testnet", 100_000_000, vec![0, 3]);
    let (blocks, _) = streamer.stream_demo(1_000);

    // Build the index
    let mut optimizer = QueryOptimizer::new();
    optimizer.index_blocks(&blocks);

    // Query for AI-agent intent patterns
    let (matches, query_time) = optimizer.query("intent");
    println!("Found {} matches in {:?}", matches.len(), query_time);

    // Temporal query (block range)
    let (windowed, _) = optimizer.query_temporal(100_000_200, 100_000_500, "swap");
    println!("Temporal matches: {}", windowed.len());

    // Compare with vanilla scan
    let (_, vanilla_time) = QueryOptimizer::vanilla_scan(&blocks, "intent");
    println!("Vanilla took: {:?}", vanilla_time);

    Ok(())
}
```

### Converting Real NEAR Lake Data

```rust
use shardlake_toolkit::streamer::streamer_message_to_shard_blocks;
use std::collections::HashSet;

// After receiving a StreamerMessage from near-lake-framework:
// let shard_blocks = streamer_message_to_shard_blocks(&msg, &selected_shards);
```

---

## Docker

```bash
docker build -t shardlake-toolkit .
docker run --rm shardlake-toolkit run --query "intent" --num-blocks 2000
```

---

## Environment Variables

| Variable | Description |
|----------|-------------|
| `RUST_LOG` | Log level (`info`, `debug`, `trace`) |
| `AWS_ACCESS_KEY_ID` | For real NEAR Lake S3 access |
| `AWS_SECRET_ACCESS_KEY` | For real NEAR Lake S3 access |
| `AWS_DEFAULT_REGION` | S3 region (default: `eu-central-1`) |

---

## Running Tests

```bash
cargo test
cargo test -- --nocapture   # See println! output
```

## Running Benchmarks

```bash
cargo bench
```
