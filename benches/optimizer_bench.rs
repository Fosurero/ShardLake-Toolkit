use criterion::{black_box, criterion_group, criterion_main, Criterion};
use shardlake_toolkit::optimizer::QueryOptimizer;
use shardlake_toolkit::streamer::ShardedStreamer;

fn bench_index_build(c: &mut Criterion) {
    let streamer = ShardedStreamer::new("testnet", 100_000_000, vec![0, 1, 2, 3]);
    let (blocks, _) = streamer.stream_demo(1_000);

    c.bench_function("index_build_1k_blocks", |b| {
        b.iter(|| {
            let mut opt = QueryOptimizer::new();
            opt.index_blocks(black_box(&blocks));
        })
    });
}

fn bench_query_intent(c: &mut Criterion) {
    let streamer = ShardedStreamer::new("testnet", 100_000_000, vec![0, 1, 2, 3]);
    let (blocks, _) = streamer.stream_demo(1_000);
    let mut opt = QueryOptimizer::new();
    opt.index_blocks(&blocks);

    c.bench_function("query_intent_indexed", |b| {
        b.iter(|| opt.query(black_box("intent")))
    });
}

fn bench_vanilla_scan(c: &mut Criterion) {
    let streamer = ShardedStreamer::new("testnet", 100_000_000, vec![0, 1, 2, 3]);
    let (blocks, _) = streamer.stream_demo(1_000);

    c.bench_function("vanilla_scan_intent", |b| {
        b.iter(|| QueryOptimizer::vanilla_scan(black_box(&blocks), "intent"))
    });
}

criterion_group!(
    benches,
    bench_index_build,
    bench_query_intent,
    bench_vanilla_scan
);
criterion_main!(benches);
