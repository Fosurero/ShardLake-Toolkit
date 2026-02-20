//! # ShardLake CLI
//!
//! `shardlake run` – stream blocks from NEAR Lake (or demo data), filter
//! by shard, apply the AI query optimizer, and print a summary table.
//!
//! ## Usage
//!
//! ```text
//! shardlake run --network testnet --start-block 100000000 --shards 0,3 --query "intent"
//! ```

use anyhow::Result;
use clap::{Parser, Subcommand};
use std::collections::HashMap;
use std::time::Instant;

use shardlake_toolkit::optimizer::QueryOptimizer;
use shardlake_toolkit::streamer::ShardedStreamer;

// ───────────────────────────────────────────────────────────────────
// CLI definition (clap derive)
// ───────────────────────────────────────────────────────────────────

#[derive(Parser)]
#[command(
    name = "shardlake",
    version,
    about = "ShardLake Toolkit – sharded archival streaming with AI query optimizer for NEAR Protocol"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Stream blocks, filter by shard, and run the AI query optimizer.
    Run {
        /// Network: "testnet" or "mainnet"
        #[arg(long, default_value = "testnet")]
        network: String,

        /// First block height to stream from
        #[arg(long, default_value_t = 100_000_000)]
        start_block: u64,

        /// Comma-separated shard IDs to stream (e.g. "0,3")
        #[arg(long, default_value = "0,3")]
        shards: String,

        /// Query pattern for the AI optimizer (method name, event, "intent", regex)
        #[arg(long, default_value = "intent")]
        query: String,

        /// Number of demo blocks to generate per shard (demo mode only)
        #[arg(long, default_value_t = 1_000)]
        num_blocks: u64,
    },
}

// ───────────────────────────────────────────────────────────────────
// Main
// ───────────────────────────────────────────────────────────────────

#[tokio::main]
async fn main() -> Result<()> {
    // Initialise structured logging
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    let cli = Cli::parse();

    match cli.command {
        Commands::Run {
            network,
            start_block,
            shards,
            query,
            num_blocks,
        } => {
            run_command(&network, start_block, &shards, &query, num_blocks).await?;
        }
    }

    Ok(())
}

// ───────────────────────────────────────────────────────────────────
// `run` sub-command implementation
// ───────────────────────────────────────────────────────────────────

async fn run_command(
    network: &str,
    start_block: u64,
    shards_csv: &str,
    query: &str,
    num_blocks: u64,
) -> Result<()> {
    let shard_ids: Vec<u64> = shards_csv
        .split(',')
        .filter_map(|s| s.trim().parse().ok())
        .collect();

    let total_shards: u64 = 4; // NEAR has 4 shards

    // ── Header ──────────────────────────────────────────────────
    println!();
    println!("  \x1b[1;36m╔═══════════════════════════════════════════════════════╗\x1b[0m");
    println!(
        "  \x1b[1;36m║\x1b[0m   \x1b[1;37m🔷  ShardLake Toolkit  v{:<27}\x1b[1;36m║\x1b[0m",
        env!("CARGO_PKG_VERSION")
    );
    println!("  \x1b[1;36m╚═══════════════════════════════════════════════════════╝\x1b[0m");
    println!();
    println!("  \x1b[1;33mNetwork:\x1b[0m      {}", network);
    println!(
        "  \x1b[1;33mStart Block:\x1b[0m  {}",
        format_num(start_block)
    );
    println!("  \x1b[1;33mShards:\x1b[0m       {:?}", shard_ids);
    println!("  \x1b[1;33mQuery:\x1b[0m        \"{}\"", query);
    println!(
        "  \x1b[1;33mMode:\x1b[0m         Demo ({} simulated blocks per shard)",
        format_num(num_blocks)
    );
    println!();

    // ── Stream ──────────────────────────────────────────────────
    let streamer = ShardedStreamer::new(network, start_block, shard_ids.clone());
    print!("  ⏳ Generating demo data …  ");
    let overall_start = Instant::now();
    let (blocks, gen_dur) = streamer.stream_demo(num_blocks);
    println!("\x1b[32mdone\x1b[0m ({:.1?})", gen_dur);

    // ── Index ───────────────────────────────────────────────────
    print!("  ⏳ Building optimizer index …  ");
    let idx_start = Instant::now();
    let mut optimizer = QueryOptimizer::new();
    optimizer.index_blocks(&blocks);
    let idx_dur = idx_start.elapsed();
    println!(
        "\x1b[32mdone\x1b[0m ({:.1?}, {} entries)",
        idx_dur,
        format_num(optimizer.total_index_entries() as u64)
    );

    // ── Optimized query ─────────────────────────────────────────
    let (opt_matches, opt_dur) = optimizer.query(query);

    // ── Vanilla baseline ────────────────────────────────────────
    // Run vanilla over ALL shards (not just selected) to show the
    // filtering advantage.
    let all_shards_streamer = ShardedStreamer::new(network, start_block, vec![]);
    let (all_blocks, _) = all_shards_streamer.stream_demo(num_blocks);
    let (van_matches, van_dur) = QueryOptimizer::vanilla_scan(&all_blocks, query);

    // ── Per-shard statistics ────────────────────────────────────
    let mut shard_stats: HashMap<u64, (u64, u64)> = HashMap::new();
    for b in &blocks {
        shard_stats.entry(b.shard_id).or_insert((0, 0)).0 += 1;
    }
    for m in &opt_matches {
        shard_stats.entry(m.shard_id).or_insert((0, 0)).1 += 1;
    }

    // ── Results table ───────────────────────────────────────────
    println!();
    println!("  \x1b[1;37m📊 Results\x1b[0m");
    println!("  ┌─────────┬────────────────┬──────────┬──────────────┐");
    println!("  │ \x1b[1mShard\x1b[0m   │ \x1b[1mBlocks\x1b[0m         │ \x1b[1mMatches\x1b[0m  │ \x1b[1mQuery Time\x1b[0m   │");
    println!("  ├─────────┼────────────────┼──────────┼──────────────┤");

    let mut total_blocks_processed: u64 = 0;
    let mut total_matches: u64 = 0;
    let mut sorted_shards: Vec<u64> = shard_stats.keys().copied().collect();
    sorted_shards.sort();

    for sid in &sorted_shards {
        let (blk_count, match_count) = shard_stats[sid];
        total_blocks_processed += blk_count;
        total_matches += match_count;
        let per_shard_time = opt_dur.as_secs_f64() / sorted_shards.len() as f64;
        println!(
            "  │ {:<7} │ {:<14} │ {:<8} │ {:<12} │",
            sid,
            format_num(blk_count),
            format_num(match_count),
            format!("{:.1}ms", per_shard_time * 1000.0),
        );
    }

    println!("  ├─────────┼────────────────┼──────────┼──────────────┤");
    println!(
        "  │ \x1b[1mTotal\x1b[0m   │ {:<14} │ {:<8} │ {:<12} │",
        format_num(total_blocks_processed),
        format_num(total_matches),
        format!("{:.1}ms", opt_dur.as_secs_f64() * 1000.0),
    );
    println!("  └─────────┴────────────────┴──────────┴──────────────┘");

    // ── Speedup comparison ──────────────────────────────────────
    let speedup = if opt_dur.as_nanos() > 0 {
        van_dur.as_secs_f64() / opt_dur.as_secs_f64()
    } else {
        f64::INFINITY
    };

    println!();
    println!(
        "  \x1b[1;32m⚡ ShardLake Optimizer:\x1b[0m {:.2}ms  (filtered {} of {} shards)",
        opt_dur.as_secs_f64() * 1000.0,
        shard_ids.len(),
        total_shards
    );
    println!(
        "  \x1b[1;31m🐌 Vanilla full scan:\x1b[0m   {:.2}ms  (all {} shards, no index)",
        van_dur.as_secs_f64() * 1000.0,
        total_shards
    );
    println!(
        "  \x1b[1;33m🚀 Speedup:\x1b[0m             {:.1}× faster",
        speedup
    );

    // ── Match type breakdown ────────────────────────────────────
    let mut type_counts: HashMap<String, usize> = HashMap::new();
    for m in &opt_matches {
        *type_counts.entry(m.match_type.to_string()).or_insert(0) += 1;
    }
    println!();
    println!("  \x1b[1;37m🔍 Match breakdown:\x1b[0m");
    for (mt, count) in &type_counts {
        println!("      {:<10} {:>6} hits", mt, count);
    }

    // ── Sample matches ──────────────────────────────────────────
    println!();
    println!("  \x1b[1;37m📋 Sample matches (first 5):\x1b[0m");
    for m in opt_matches.iter().take(5) {
        println!(
            "      Block {} │ Shard {} │ [{}] {}",
            format_num(m.block_height),
            m.shard_id,
            m.match_type,
            truncate_str(&m.matched_text, 60),
        );
    }

    // ── Footer ──────────────────────────────────────────────────
    let total_elapsed = overall_start.elapsed();
    println!();
    println!(
        "  \x1b[1;32m✅ Complete.\x1b[0m  {} events matched query \"{}\" across {} shards in {:.1?}.",
        format_num(total_matches),
        query,
        shard_ids.len(),
        total_elapsed,
    );
    println!(
        "     Indexed {} blocks, {} receipts, {} unique methods.",
        format_num(optimizer.blocks_indexed),
        format_num(optimizer.receipts_indexed),
        optimizer.unique_methods(),
    );
    println!();
    println!(
        "  \x1b[90mVanilla comparison used {} blocks across all {} shards ({} matches).\x1b[0m",
        format_num(all_blocks.len() as u64),
        total_shards,
        format_num(van_matches.len() as u64)
    );
    println!();

    Ok(())
}

// ───────────────────────────────────────────────────────────────────
// Formatting helpers
// ───────────────────────────────────────────────────────────────────

/// Format a u64 with thousands separators: 1000000 → "1,000,000"
fn format_num(n: u64) -> String {
    let s = n.to_string();
    let mut result = String::new();
    for (i, c) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            result.push(',');
        }
        result.push(c);
    }
    result.chars().rev().collect()
}

fn truncate_str(s: &str, max: usize) -> String {
    if s.len() <= max {
        s.to_string()
    } else {
        format!("{}…", &s[..max])
    }
}
