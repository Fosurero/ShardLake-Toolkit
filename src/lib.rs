//! # ShardLake Toolkit
//!
//! An open-source extension of [`near-lake-framework`](https://github.com/near/near-lake-framework-rs)
//! for **sharded archival nodes** with an **AI query optimizer**.
//!
//! ## Features
//!
//! - **Shard-filtered streaming**: Stream only the shards you need, reducing memory
//!   and CPU overhead for archival indexers.
//! - **AI query optimizer**: Pre-indexed, bloom-filter-accelerated pattern matching
//!   for method names, event logs, and AI-agent "intent" patterns.
//! - **Temporal queries**: Efficiently locate blocks and receipts within time ranges.
//! - **CLI**: `shardlake run` command for quick experimentation and benchmarking.
//!
//! ## Quick Start
//!
//! ```rust,no_run
//! use shardlake_toolkit::streamer::ShardedStreamer;
//! use shardlake_toolkit::optimizer::QueryOptimizer;
//!
//! #[tokio::main]
//! async fn main() -> anyhow::Result<()> {
//!     let streamer = ShardedStreamer::new(
//!         "testnet",
//!         100_000_000,
//!         vec![0, 3],
//!     );
//!     let optimizer = QueryOptimizer::new();
//!     // Stream and query — see examples/ for full usage
//!     Ok(())
//! }
//! ```

pub mod optimizer;
pub mod streamer;

// ───────────────────────────────────────────────────────────────────
// Core domain types shared across modules
// ───────────────────────────────────────────────────────────────────

use serde::{Deserialize, Serialize};
use std::fmt;

/// Represents a single block's data scoped to one shard.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShardBlock {
    /// NEAR block height
    pub block_height: u64,
    /// Block timestamp in nanoseconds since UNIX epoch
    pub block_timestamp_ns: u64,
    /// Shard identifier (0-based)
    pub shard_id: u64,
    /// Transactions included in this shard's chunk
    pub transactions: Vec<TransactionData>,
    /// Receipts (execution outcomes) for this shard
    pub receipts: Vec<ReceiptData>,
}

/// Simplified transaction data extracted from NEAR streamer messages.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransactionData {
    pub hash: String,
    pub signer_id: String,
    pub receiver_id: String,
    pub method_name: Option<String>,
    pub args_json: Option<String>,
}

/// Simplified receipt / execution-outcome data.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReceiptData {
    pub receipt_id: String,
    pub receiver_id: String,
    pub logs: Vec<String>,
    pub method_name: Option<String>,
}

/// The kind of content that matched a query.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum MatchType {
    /// A FunctionCall action whose method name matched
    MethodName,
    /// A log line emitted during execution
    EventLog,
    /// An AI-agent intent pattern (e.g. "intent:swap")
    Intent,
}

impl fmt::Display for MatchType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MatchType::MethodName => write!(f, "method"),
            MatchType::EventLog => write!(f, "event"),
            MatchType::Intent => write!(f, "intent"),
        }
    }
}

/// A single query hit returned by [`optimizer::QueryOptimizer`].
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueryMatch {
    pub block_height: u64,
    pub shard_id: u64,
    pub match_type: MatchType,
    /// The text fragment that matched (method name, log line, …)
    pub matched_text: String,
    /// Human-readable context snippet
    pub context: String,
}
