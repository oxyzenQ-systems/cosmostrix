// SPDX-FileCopyrightText: 2025-2026 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
// Independent nanosecond-precision probe (no dependencies).
//
// Proves on this machine, for the same clock primitive the repo's
// code paths use (std::time::Instant -> CLOCK_MONOTONIC):
//   1. consecutive readings differ by real nanosecond-scale values
//      with many DISTINCT results - not quantized to microseconds
//      or milliseconds (the "gimmick" test);
//   2. durations round-trip exactly through as_nanos() -> u128;
//   3. the f64 nanos conversion the repo's math uses is integer-exact
//      over seconds-scale deltas (the 2^53 ns precision wall);
//   4. the repo's write-latency pattern (Instant -> elapsed ->
//      as_nanos as u64) yields sub-microsecond real values.
use std::time::{Duration, Instant};

fn main() {
    // -- 1. The distribution of consecutive-pair deltas.
    const N: usize = 200_000;
    let mut deltas: Vec<u128> = Vec::with_capacity(N);
    let mut prev = Instant::now();
    for _ in 0..N {
        let now = Instant::now();
        deltas.push(now.saturating_duration_since(prev).as_nanos());
        prev = now;
    }
    deltas.sort_unstable();
    let distinct: std::collections::HashSet<u128> = deltas.iter().copied().collect();
    let median = deltas[N / 2];
    let p99 = deltas[N * 99 / 100];
    println!(
        "samples={} min={}ns median={}ns p99={}ns max={}ns distinct_values={}",
        N,
        deltas[0],
        median,
        p99,
        deltas[N - 1],
        distinct.len()
    );
    // The gimmick discriminator: a microsecond-granular clock would
    // make every delta a multiple of 1000 with <= a handful of
    // distinct values at this scale.
    let ns_granular = deltas.iter().any(|d| d % 1000 != 0);
    println!("sub-microsecond deltas observed: {}", ns_granular);
    assert!(
        distinct.len() > 100,
        "clock looks quantized - ns precision is a gimmick on this platform"
    );
    assert!(
        ns_granular,
        "no sub-microsecond delta observed - ns precision is a gimmick on this platform"
    );

    // -- 2. Exact round trip through Duration::as_nanos().
    let d = Duration::new(3600, 123_456_789);
    assert_eq!(d.as_nanos(), 3_600_123_456_789u128);
    println!(
        "as_nanos round trip exact: 3600s+123456789ns -> {} ns",
        d.as_nanos()
    );

    // -- 3. The f64 wall: seconds-scale deltas stay integer-exact.
    let one_hour_ns: u128 = Duration::new(3600, 0).as_nanos();
    let as_f64 = one_hour_ns as f64;
    println!(
        "one hour = {} ns; as f64 = {:.1} (integer-exact: {})",
        one_hour_ns,
        as_f64,
        as_f64 == one_hour_ns as f64 && as_f64.fract() == 0.0 && as_f64 as u128 == one_hour_ns
    );
    assert_eq!(
        as_f64 as u128, one_hour_ns,
        "f64 lost ns precision within the 2^53 wall"
    );

    // -- 4. The repo's io_recovery write-latency pattern, live.
    let mut seen_sub_us = 0u32;
    for _ in 0..10_000 {
        let start = Instant::now();
        let payload = [0u8; 64]; // the measured "write"
        let _ = std::hint::black_box(&payload);
        let ns = start.elapsed().as_nanos() as u64;
        if ns > 0 && ns < 1_000 {
            seen_sub_us += 1;
        }
    }
    println!(
        "io_recovery pattern (Instant -> elapsed().as_nanos() as u64): {} of 10,000 probes measured a real 1-999 ns latency",
        seen_sub_us
    );
    assert!(
        seen_sub_us > 0,
        "no sub-microsecond measurement survived the u64 ns path"
    );

    println!();
    println!(
        "VERDICT: nanosecond precision is REAL on this platform (CLOCK_MONOTONIC, Rust std Instant)"
    );
}
