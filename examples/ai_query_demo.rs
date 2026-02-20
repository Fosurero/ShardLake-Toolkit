//! # Example: AI Query Optimizer Demo
//!
//! Shows the full pipeline: generate demo data → build optimizer index →
//! run several query patterns → compare with a vanilla full-scan.
//!
//! ## Running
//!
//! ```bash
//! cargo run --example ai_query_demo
//! ```

use shardlake_toolkit::optimizer::QueryOptimizer;
use shardlake_toolkit::streamer::ShardedStreamer;
use shardlake_toolkit::MatchType;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();

    println!("ShardLake Toolkit – AI Query Optimizer Demo");
    println!("============================================");
    println!();

    // ── 1. Generate demo data (all 4 shards, 2 000 blocks) ──────
    let streamer = ShardedStreamer::new("testnet", 100_000_000, vec![0, 1, 2, 3]);
    let (blocks, gen_dur) = streamer.stream_demo(2_000);
    println!(
        "Generated {} ShardBlocks in {:.2?}",
        blocks.len(),
        gen_dur
    );

    // ── 2. Build the optimizer index ────────────────────────────
    let mut optimizer = QueryOptimizer::new();
    let idx_start = std::time::Instant::now();
    optimizer.index_blocks(&blocks);
    let idx_dur = idx_start.elapsed();
    println!(
        "Indexed {} blocks, {} receipts → {} index entries in {:.2?}",
        optimizer.blocks_indexed,
        optimizer.receipts_indexed,
        optimizer.total_index_entries(),
        idx_dur
    );
    println!();

    // ── 3. Run a battery of queries ─────────────────────────────
    let queries = [
        ("ft_transfer", "Token transfers (NEP-141)"),
        ("nft_mint", "NFT mints (NEP-171)"),
        ("intent", "AI-agent intent patterns"),
        ("swap", "DEX swap operations"),
        ("ft_transfer|nft_mint", "Regex: transfers OR mints"),
    ];

    println!("┌──────────────────────────┬─────────┬──────────┬──────────────┐");
    println!(
        "│ {:<24} │ {:<7} │ {:<8} │ {:<12} │",
        "Query", "Matches", "Intents", "Time"
    );
    println!("├──────────────────────────┼─────────┼──────────┼──────────────┤");

    for (pattern, _desc) in &queries {
        let (matches, dur) = optimizer.query(pattern);
        let intents = matches
            .iter()
            .filter(|m| m.match_type == MatchType::Intent)
            .count();
        println!(
            "│ {:<24} │ {:<7} │ {:<8} │ {:<12} │",
            pattern,
            matches.len(),
            intents,
            format!("{:.2}ms", dur.as_secs_f64() * 1000.0),
        );
    }

    println!("└──────────────────────────┴─────────┴──────────┴──────────────┘");
    println!();

    // ── 4. Temporal query demo ──────────────────────────────────
    let from = 100_000_500;
    let to = 100_000_700;
    let (temporal, t_dur) = optimizer.query_temporal(from, to, "intent");
    println!(
        "Temporal query (blocks {}–{}): {} 'intent' matches in {:.2?}",
        from,
        to,
        temporal.len(),
        t_dur
    );
    println!();

    // ── 5. Optimizer vs Vanilla benchmark ───────────────────────
    println!("Benchmark: Optimizer vs Vanilla full-scan");
    println!("──────────────────────────────────────────");

    let (opt_res, opt_dur) = optimizer.query("intent");
    let (van_res, van_dur) = QueryOptimizer::vanilla_scan(&blocks, "intent");

    let speedup = if opt_dur.as_nanos() > 0 {
        van_dur.as_secs_f64() / opt_dur.as_secs_f64()
    } else {
        f64::INFINITY
    };

    println!(
        "  Optimizer:  {} matches in {:.3}ms",
        opt_res.len(),
        opt_dur.as_secs_f64() * 1000.0
    );
    println!(
        "  Vanilla:    {} matches in {:.3}ms",
        van_res.len(),
        van_dur.as_secs_f64() * 1000.0
    );
    println!("  Speedup:    {:.1}×", speedup);
    println!();

    // ── 6. Print some sample intent matches ─────────────────────
    let intent_matches: Vec<_> = opt_res
        .iter()
        .filter(|m| m.match_type == MatchType::Intent)
        .take(5)
        .collect();

    if !intent_matches.is_empty() {
        println!("Sample intent matches:");
        for m in intent_matches {
            println!(
                "  Block {} | Shard {} | {}",
                m.block_height, m.shard_id, m.matched_text
            );
        }
        println!();
    }

    println!("✅ AI Query Optimizer demo complete.");

    Ok(())
}
