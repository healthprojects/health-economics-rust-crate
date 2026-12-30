//! Criterion 0.8 performance benchmarks for representative health-economics workloads.

use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};
use health_economics::markov_cohort_simulation::simulate_cohort;
use health_economics::net_monetary_benefit::net_monetary_benefit;
use health_economics::probabilistic_sensitivity_analysis::{
    MigrationCase, simulate_migration_net_benefits,
};

fn bench_core(c: &mut Criterion) {
    c.bench_function("scalar_net_monetary_benefit", |b| {
        b.iter(|| {
            black_box(net_monetary_benefit(
                black_box(30.0),
                black_box(400_000.0),
                black_box(20_000.0),
            ))
        });
    });

    let transition = [vec![0.9, 0.1], vec![0.0, 1.0]];
    c.bench_function("markov_40_cycle_two_state", |b| {
        b.iter(|| {
            black_box(simulate_cohort(
                black_box(&[1.0, 0.0]),
                black_box(&transition),
                black_box(&[1_000.0, 0.0]),
                black_box(&[0.8, 0.0]),
                black_box(1.0),
                black_box(40),
                black_box(0.035),
            ))
        });
    });

    let migration = MigrationCase {
        cost_mean: 800_000.0,
        cost_sd: 200_000.0,
        benefit_mean: 350_000.0,
        benefit_sd: 150_000.0,
        duration_low: 3.0,
        duration_high: 6.0,
    };
    c.bench_function("psa_10000_draw_migration", |b| {
        b.iter(|| {
            black_box(simulate_migration_net_benefits(
                black_box(&migration),
                black_box(10_000),
                black_box(42),
            ))
        });
    });
}

criterion_group!(benches, bench_core);
criterion_main!(benches);
