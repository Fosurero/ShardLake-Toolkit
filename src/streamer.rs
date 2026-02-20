//! # Sharded Archival Streamer
//!
//! Wraps [`near_lake_framework`] to provide **shard-filtered** streaming.
//! Only the shards you care about are materialised in memory, which can
//! cut resource usage by up to `(total_shards / selected_shards)×`.
//!
//! The module also ships a **demo data generator** so the toolkit can be
//! exercised without AWS credentials or a live NEAR Lake S3 bucket.

use crate::{ReceiptData, ShardBlock, TransactionData};
use rand::Rng;
use std::collections::HashSet;
use std::time::Instant;

// Re-export near-lake types so downstream can use them if needed.
pub use near_lake_framework::near_indexer_primitives;
pub use near_lake_framework::LakeConfigBuilder;

// ───────────────────────────────────────────────────────────────────
// Configuration
// ───────────────────────────────────────────────────────────────────

/// Extended configuration for shard-filtered NEAR Lake streaming.
#[derive(Debug, Clone)]
pub struct ShardedLakeConfig {
    /// `"mainnet"` or `"testnet"`
    pub network: String,
    /// First block height to stream from
    pub start_block_height: u64,
    /// Which shard ids to retain (empty = all)
    pub shard_ids: HashSet<u64>,
    /// Total number of shards on the network (4 for mainnet / testnet)
    pub total_shards: u64,
}

impl ShardedLakeConfig {
    pub fn new(network: &str, start_block: u64, shards: Vec<u64>) -> Self {
        Self {
            network: network.to_string(),
            start_block_height: start_block,
            shard_ids: shards.into_iter().collect(),
            total_shards: 4, // NEAR currently has 4 shards
        }
    }
}

// ───────────────────────────────────────────────────────────────────
// Sharded Streamer
// ───────────────────────────────────────────────────────────────────

/// High-level streaming handle that filters blocks by shard.
pub struct ShardedStreamer {
    pub config: ShardedLakeConfig,
}

impl ShardedStreamer {
    pub fn new(network: &str, start_block: u64, shards: Vec<u64>) -> Self {
        Self {
            config: ShardedLakeConfig::new(network, start_block, shards),
        }
    }

    /// Build a real `near_lake_framework::LakeConfig`.
    ///
    /// Requires valid AWS credentials (or S3-compatible endpoint) in the
    /// environment.  For local testing, use [`Self::stream_demo`] instead.
    #[allow(dead_code)]
    pub fn build_lake_config(&self) -> anyhow::Result<near_lake_framework::LakeConfig> {
        let mut builder = LakeConfigBuilder::default();
        builder = match self.config.network.as_str() {
            "mainnet" => builder.mainnet(),
            _ => builder.testnet(),
        };
        builder
            .start_block_height(self.config.start_block_height)
            .build()
            .map_err(|e| anyhow::anyhow!("{}", e))
    }

    /// Returns `true` if the given shard should be retained.
    #[inline]
    pub fn should_include_shard(&self, shard_id: u64) -> bool {
        self.config.shard_ids.is_empty() || self.config.shard_ids.contains(&shard_id)
    }

    // ───────────────────────────────────────────────────────────────
    // Demo / simulation mode
    // ───────────────────────────────────────────────────────────────

    /// Generate `num_blocks` synthetic [`ShardBlock`]s for each selected
    /// shard.  Used by the CLI demo mode so the toolkit can be exercised
    /// without cloud credentials.
    pub fn stream_demo(&self, num_blocks: u64) -> (Vec<ShardBlock>, std::time::Duration) {
        let start = Instant::now();
        let mut rng = rand::thread_rng();
        let mut blocks = Vec::new();

        let target_shards: Vec<u64> = if self.config.shard_ids.is_empty() {
            (0..self.config.total_shards).collect()
        } else {
            self.config.shard_ids.iter().copied().collect()
        };

        // Well-known method names found on NEAR
        let methods = [
            "ft_transfer",
            "ft_transfer_call",
            "near_deposit",
            "storage_deposit",
            "nft_mint",
            "swap",
            "execute",
            "submit",
            "create_account",
            "add_request_and_confirm",
        ];

        // Simulated log lines (some carry AI-agent intent patterns)
        let log_templates = [
            "EVENT_JSON:{\"standard\":\"nep141\",\"event\":\"ft_transfer\",\"data\":[{\"amount\":\"1000000\"}]}",
            "intent:swap NEAR->USDT amount=50",
            "Transferred 10 NEAR to alice.testnet",
            "EVENT_JSON:{\"standard\":\"nep171\",\"event\":\"nft_mint\",\"data\":[{\"token_id\":\"42\"}]}",
            "intent:bridge ETH->NEAR",
            "Storage deposit of 0.01 NEAR",
            "intent:delegate stake=100",
            "Receipt processed successfully",
            "Cross-contract call to oracle.near",
            "intent:query price_feed NEAR/USD",
        ];

        let accounts = [
            "alice.testnet",
            "bob.testnet",
            "relay.intents.near",
            "v2.ref-finance.near",
            "wrap.testnet",
            "oracle.testnet",
            "dao.sputnik-v2.testnet",
        ];

        for blk in 0..num_blocks {
            let height = self.config.start_block_height + blk;
            // Nanosecond timestamp — roughly 1 second per block
            let ts_ns = 1_700_000_000_000_000_000u64 + blk * 1_000_000_000;

            for &shard_id in &target_shards {
                let tx_count = rng.gen_range(0..6);
                let receipt_count = rng.gen_range(1..8);

                let transactions: Vec<TransactionData> = (0..tx_count)
                    .map(|i| {
                        let method = methods[rng.gen_range(0..methods.len())];
                        TransactionData {
                            hash: format!("{:016x}{:016x}", height, i),
                            signer_id: accounts[rng.gen_range(0..accounts.len())].to_string(),
                            receiver_id: accounts[rng.gen_range(0..accounts.len())].to_string(),
                            method_name: Some(method.to_string()),
                            args_json: Some(format!(
                                "{{\"amount\":\"{}\"}}",
                                rng.gen_range(1..100_000)
                            )),
                        }
                    })
                    .collect();

                let receipts: Vec<ReceiptData> = (0..receipt_count)
                    .map(|i| {
                        let method = methods[rng.gen_range(0..methods.len())];
                        let log = log_templates[rng.gen_range(0..log_templates.len())];
                        let num_logs = rng.gen_range(0..3);
                        ReceiptData {
                            receipt_id: format!("{:016x}{:04x}{:04x}", height, shard_id, i),
                            receiver_id: accounts[rng.gen_range(0..accounts.len())].to_string(),
                            logs: (0..num_logs).map(|_| log.to_string()).collect(),
                            method_name: Some(method.to_string()),
                        }
                    })
                    .collect();

                blocks.push(ShardBlock {
                    block_height: height,
                    block_timestamp_ns: ts_ns,
                    shard_id,
                    transactions,
                    receipts,
                });
            }
        }

        let elapsed = start.elapsed();
        (blocks, elapsed)
    }
}

// ───────────────────────────────────────────────────────────────────
// Conversion from real NEAR Lake types ➜ ShardBlock
// ───────────────────────────────────────────────────────────────────

/// Convert a real `StreamerMessage` into a `Vec<ShardBlock>`, keeping only
/// the shards listed in `selected`.  Pass an empty set to keep all.
pub fn streamer_message_to_shard_blocks(
    msg: &near_indexer_primitives::StreamerMessage,
    selected: &HashSet<u64>,
) -> Vec<ShardBlock> {
    let height = msg.block.header.height;
    let ts = msg.block.header.timestamp_nanosec;

    msg.shards
        .iter()
        .filter(|s| {
            let sid: u64 = s.shard_id.into();
            selected.is_empty() || selected.contains(&sid)
        })
        .map(|shard| {
            // Extract transactions from chunk (if present)
            let transactions = shard
                .chunk
                .as_ref()
                .map(|c| {
                    c.transactions
                        .iter()
                        .map(|tx| {
                            let (method, args) =
                                extract_method_from_actions(&tx.transaction.actions);
                            TransactionData {
                                hash: tx.transaction.hash.to_string(),
                                signer_id: tx.transaction.signer_id.to_string(),
                                receiver_id: tx.transaction.receiver_id.to_string(),
                                method_name: method,
                                args_json: args,
                            }
                        })
                        .collect()
                })
                .unwrap_or_default();

            // Extract receipts from execution outcomes
            let receipts = shard
                .receipt_execution_outcomes
                .iter()
                .map(|reo| {
                    let logs: Vec<String> = reo.execution_outcome.outcome.logs.clone();
                    let method = extract_method_from_receipt(&reo.receipt);
                    ReceiptData {
                        receipt_id: reo.execution_outcome.id.to_string(),
                        receiver_id: reo.receipt.receiver_id.to_string(),
                        logs,
                        method_name: method,
                    }
                })
                .collect();

            ShardBlock {
                block_height: height,
                block_timestamp_ns: ts,
                shard_id: {
                    let sid: u64 = shard.shard_id.into();
                    sid
                },
                transactions,
                receipts,
            }
        })
        .collect()
}

// ───────────────────────────────────────────────────────────────────
// Helpers for extracting method names from NEAR primitive types
// ───────────────────────────────────────────────────────────────────

fn extract_method_from_actions(
    actions: &[near_indexer_primitives::views::ActionView],
) -> (Option<String>, Option<String>) {
    for action in actions {
        if let near_indexer_primitives::views::ActionView::FunctionCall {
            method_name, args, ..
        } = action
        {
            let args_str = String::from_utf8(args.clone().into()).ok();
            return (Some(method_name.clone()), args_str);
        }
    }
    (None, None)
}

fn extract_method_from_receipt(
    receipt: &near_indexer_primitives::views::ReceiptView,
) -> Option<String> {
    if let near_indexer_primitives::views::ReceiptEnumView::Action { actions, .. } =
        &receipt.receipt
    {
        for action in actions {
            if let near_indexer_primitives::views::ActionView::FunctionCall {
                method_name, ..
            } = action
            {
                return Some(method_name.clone());
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn demo_generates_expected_blocks() {
        let streamer = ShardedStreamer::new("testnet", 100_000_000, vec![0, 3]);
        let (blocks, elapsed) = streamer.stream_demo(100);

        // 100 blocks × 2 shards = 200 ShardBlocks
        assert_eq!(blocks.len(), 200);
        // All blocks should be for shard 0 or 3
        for b in &blocks {
            assert!(b.shard_id == 0 || b.shard_id == 3);
        }
        println!("Generated {} demo blocks in {:?}", blocks.len(), elapsed);
    }

    #[test]
    fn shard_filter_works() {
        let streamer = ShardedStreamer::new("testnet", 1, vec![2]);
        assert!(streamer.should_include_shard(2));
        assert!(!streamer.should_include_shard(0));
        assert!(!streamer.should_include_shard(3));
    }
}
