use criterion::{Criterion, criterion_group, criterion_main};
use petfinder_core::FundingBreakdown;

fn funding(c: &mut Criterion) {
    let value = FundingBreakdown {
        revenue_minor: 10_000,
        refunds_minor: 100,
        payment_fees_minor: 200,
        operating_costs_minor: 300,
    };
    c.bench_function("net_funds_minor_units", |b| {
        b.iter(|| std::hint::black_box(value).net_minor())
    });
}
criterion_group!(benches, funding);
criterion_main!(benches);
