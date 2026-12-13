// Benchmarks for logging — filter construction and subscriber init cost.
use criterion::{Criterion, criterion_group, criterion_main};
use logging_lint_arwaky::LogVerbosity;
use logging_lint_arwaky::SubscriberInit;

fn bench_filter_construction(c: &mut Criterion) {
    c.bench_function("filter_construction", |b| {
        let subscriber = SubscriberInit::default();
        b.iter(|| {
            [
                LogVerbosity::Default,
                LogVerbosity::Info,
                LogVerbosity::Debug,
            ]
            .into_iter()
            .for_each(|v| {
                let _ = subscriber.build_filter(v);
            })
        })
    });
}

fn bench_filter_directive(c: &mut Criterion) {
    // Measuring a single `&'static str` match lands in the sub-nanosecond
    // (ps) range, where shared-runner noise dominates — run 48861130092
    // showed +131% "regression" on unchanged code. Batch 1024 directives
    // so the measurement sits at µs scale and baseline comparisons stay
    // meaningful.
    c.bench_function("filter_directive_string", |b| {
        let v = std::hint::black_box(LogVerbosity::Debug);
        b.iter(|| {
            let mut acc = std::hint::black_box(0usize);
            for _ in 0..1024 {
                acc += v.filter_directive().len()
            }
            acc
        })
    });
}

criterion_group!(benches, bench_filter_construction, bench_filter_directive);
criterion_main!(benches);
