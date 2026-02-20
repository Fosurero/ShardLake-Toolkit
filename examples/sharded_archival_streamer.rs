//! # Example: Sharded Archival Streamer
//!
//! Demonstrates how to use `ShardedStreamer` to stream only specific
//! shards and convert them to `ShardBlock` domain objects.
//!
//! ## Running
//!
//! ```bash
//! # Demo mode (no AWS credentials needed):
//! cargo run --example sharded_archival_streamer
//! ```

use shardlake_toolkit::streamer::ShardedStreamer;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();

    // ── Configuration ───────────────────────────────────────────
    let network = "testnet";
    let start_block: u64 = 100_000_000;
    let selected_shards = vec![0, 3]; // Only stream shards 0 and 3

    println!("ShardLake Toolkit – Sharded Archival Streamer Example");
    println!("=====================================================");
    println!("Network:      {}", network);
    println!("Start block:  {}", start_block);
    println!("Shards:       {:?}", selected_shards);
    println!();

    // ── Create streamer ─────────────────────────────────────────
    let streamer = ShardedStreamer::new(network, start_block, selected_shards.clone());

    // ── Demo mode: generate synthetic data ──────────────────────
    println!("Streaming 500 demo blocks per shard …");
    let (blocks, duration) = streamer.stream_demo(500);

    println!(
        "Received {} ShardBlock records in {:.2?}",
        blocks.len(),
        duration
    );

    // ── Basic statistics ────────────────────────────────────────
    let mut shard_counts = std::collections::HashMap::new();
    let mut total_txs: usize = 0;
    let mut total_receipts: usize = 0;

    for block in &blocks {
        *shard_counts.entry(block.shard_id).or_insert(0u64) += 1;
        total_txs += block.transactions.len();
        total_receipts += block.receipts.len();
    }

    println!();
    println!("Per-shard block counts:");
    for (shard, count) in &shard_counts {
        println!("  Shard {}: {} blocks", shard, count);
    }
    println!();
    println!("Total transactions: {}", total_txs);
    println!("Total receipts:     {}", total_receipts);
    println!();

    // ── Show that non-selected shards are excluded ──────────────
    let all_shard_ids: Vec<u64> = blocks.iter().map(|b| b.shard_id).collect();
    let has_shard_1 = all_shard_ids.contains(&1);
    let has_shard_2 = all_shard_ids.contains(&2);
    println!(
        "Shard 1 present: {} (expected: false)",
        has_shard_1
    );
    println!(
        "Shard 2 present: {} (expected: false)",
        has_shard_2
    );
    println!();

    // ── Print a few sample blocks ───────────────────────────────
    println!("Sample blocks:");
    for block in blocks.iter().take(3) {
        println!(
            "  Block #{} | Shard {} | {} txs | {} receipts",
            block.block_height,
            block.shard_id,
            block.transactions.len(),
            block.receipts.len(),
        );
        for tx in block.transactions.iter().take(2) {
            println!(
                "    TX {} → {} method={:?}",
                tx.signer_id, tx.receiver_id, tx.method_name
            );
        }
    }

    println!();
    println!("✅ Sharded archival streamer example complete.");

    Ok(())
}
