use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion, Throughput};
use unpua::{contains_pua, count_pua, is_pua, Unpua};

fn bench_is_pua(c: &mut Criterion) {
    let mut group = c.benchmark_group("is_pua");
    let cases = [
        ("ascii", 'A'),
        ("cjk", '中'),
        ("pua_start", '\u{E000}'),
        ("pua_end", '\u{F8FF}'),
        ("sup_pua", '\u{100000}'),
    ];
    for (name, ch) in &cases {
        group.bench_with_input(BenchmarkId::from_parameter(name), ch, |b, &ch| {
            b.iter(|| is_pua(black_box(ch)))
        });
    }
    group.finish();
}

fn bench_contains_pua(c: &mut Criterion) {
    let mut group = c.benchmark_group("contains_pua");

    // No PUA — must scan the whole string
    let no_pua_1k = "A".repeat(1_000);
    let no_pua_10k = "A".repeat(10_000);
    let no_pua_100k = "A".repeat(100_000);

    for (name, s) in [("1k_no_pua", &no_pua_1k), ("10k_no_pua", &no_pua_10k), ("100k_no_pua", &no_pua_100k)] {
        group.throughput(Throughput::Bytes(s.len() as u64));
        group.bench_with_input(BenchmarkId::from_parameter(name), s, |b, s| {
            b.iter(|| contains_pua(black_box(s)))
        });
    }

    // PUA at start — should exit immediately
    let pua_start: String = std::iter::once('\u{E000}').chain(std::iter::repeat('A').take(99_999)).collect();
    group.throughput(Throughput::Bytes(pua_start.len() as u64));
    group.bench_with_input(BenchmarkId::from_parameter("100k_pua_at_start"), &pua_start, |b, s| {
        b.iter(|| contains_pua(black_box(s)))
    });

    // PUA at end — must scan everything
    let pua_end: String = std::iter::repeat('A').take(99_999).chain(std::iter::once('\u{E000}')).collect();
    group.throughput(Throughput::Bytes(pua_end.len() as u64));
    group.bench_with_input(BenchmarkId::from_parameter("100k_pua_at_end"), &pua_end, |b, s| {
        b.iter(|| contains_pua(black_box(s)))
    });

    group.finish();
}

fn bench_count_pua(c: &mut Criterion) {
    let mut group = c.benchmark_group("count_pua");

    let no_pua_10k = "A".repeat(10_000);
    group.throughput(Throughput::Bytes(no_pua_10k.len() as u64));
    group.bench_with_input(BenchmarkId::from_parameter("10k_no_pua"), &no_pua_10k, |b, s| {
        b.iter(|| count_pua(black_box(s)))
    });

    // Every other char is PUA
    let mixed: String = std::iter::repeat(['A', '\u{E000}'])
        .take(5_000)
        .flatten()
        .collect();
    group.throughput(Throughput::Bytes(mixed.len() as u64));
    group.bench_with_input(BenchmarkId::from_parameter("10k_50pct_pua"), &mixed, |b, s| {
        b.iter(|| count_pua(black_box(s)))
    });

    group.finish();
}

fn bench_resolve(c: &mut Criterion) {
    let mut group = c.benchmark_group("resolve");

    // Non-PUA passthrough
    group.bench_function("non_pua_ascii", |b| {
        let u = Unpua::new();
        b.iter(|| u.resolve(black_box('A')))
    });

    // Unmapped PUA (NFKC disabled, the default)
    group.bench_function("unmapped_pua", |b| {
        let u = Unpua::new();
        b.iter(|| u.resolve(black_box('\u{E000}')))
    });

    // Unmapped PUA with NFKC fallback enabled
    group.bench_function("unmapped_pua_nfkc", |b| {
        let u = Unpua::new().with_nfkc_fallback(true);
        b.iter(|| u.resolve(black_box('\u{E000}')))
    });

    // Mapped PUA (small table, 1 entry)
    group.bench_function("mapped_1_entry", |b| {
        let mut u = Unpua::new();
        u.register('\u{E000}', 'A');
        b.iter(|| u.resolve(black_box('\u{E000}')))
    });

    // Mapped PUA (large table, 10000 entries)
    group.bench_function("mapped_10k_entries", |b| {
        let mut u = Unpua::new();
        for i in 0..10_000u32 {
            u.register(char::from_u32(0xE000 + i).unwrap(), 'A');
        }
        b.iter(|| u.resolve(black_box('\u{E000}')))
    });

    group.finish();
}

fn bench_convert(c: &mut Criterion) {
    let mut group = c.benchmark_group("convert");

    // Short string, no PUA
    group.bench_function("short_no_pua", |b| {
        let u = Unpua::new();
        let s = "Hello, 世界! 🌍";
        b.iter(|| u.convert(black_box(s)))
    });

    // String with no PUA — should be near zero-cost
    let no_pua_10k = "A".repeat(10_000);
    group.throughput(Throughput::Bytes(no_pua_10k.len() as u64));
    group.bench_with_input(BenchmarkId::from_parameter("10k_no_pua"), &no_pua_10k, |b, s| {
        let u = Unpua::new();
        b.iter(|| u.convert(black_box(s)))
    });

    // 10% PUA, all mapped
    let mut u = Unpua::new();
    u.register('\u{E000}', 'X');
    let s: String = (0..10_000)
        .map(|i| if i % 10 == 0 { '\u{E000}' } else { 'A' })
        .collect();
    group.throughput(Throughput::Bytes(s.len() as u64));
    group.bench_with_input(BenchmarkId::from_parameter("10k_10pct_mapped"), &s, |b, s| {
        b.iter(|| u.convert(black_box(s)))
    });

    // 100% PUA, all mapped
    let mut u = Unpua::new();
    u.register('\u{E000}', 'X');
    let s_pua: String = std::iter::repeat('\u{E000}').take(10_000).collect();
    group.throughput(Throughput::Bytes(s_pua.len() as u64));
    group.bench_with_input(BenchmarkId::from_parameter("10k_all_mapped"), &s_pua, |b, s| {
        b.iter(|| u.convert(black_box(s)))
    });

    // Large mapping table (10k entries), convert 10k chars
    let mut u_big = Unpua::new();
    for i in 0..10_000u32 {
        u_big.register(char::from_u32(0xE000 + i).unwrap(), 'A');
    }
    let s_many: String = (0..10_000)
        .map(|i| char::from_u32(0xE000 + i).unwrap())
        .collect();
    group.throughput(Throughput::Bytes(s_many.len() as u64));
    group.bench_with_input(BenchmarkId::from_parameter("10k_big_table"), &s_many, |b, s| {
        b.iter(|| u_big.convert(black_box(s)))
    });

    group.finish();
}

criterion_group!(
    benches,
    bench_is_pua,
    bench_contains_pua,
    bench_count_pua,
    bench_resolve,
    bench_convert,
);
criterion_main!(benches);
