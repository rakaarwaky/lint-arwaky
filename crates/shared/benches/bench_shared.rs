use criterion::{Criterion, criterion_group, criterion_main};

fn bench_shared(c: &mut Criterion) {
    c.bench_function("shared_path_normalize", |b| {
        b.iter(|| {
            let path = shared::taxonomy_path_vo::FilePath::new(
                "/home/user/../../project/src/main.rs".to_string(),
            )
            .unwrap();
            std::hint::black_box(&path);
        });
    });
}

criterion_group!(benches, bench_shared);
criterion_main!(benches);
