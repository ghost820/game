use core::arch::asm;
use core::sync::atomic::{AtomicU64, Ordering};
use core::time::Duration;

static TSC_FREQUENCY: AtomicU64 = AtomicU64::new(0);

pub fn calibrate(now: impl Fn() -> Duration, sleep_until: impl FnOnce(Duration)) {
    let start_time = now();
    let start_tsc = rdtsc();

    sleep_until(start_time + Duration::from_secs(1));

    let elapsed_time = now() - start_time;
    let elapsed_tsc = rdtsc() - start_tsc;

    let frequency = (u128::from(elapsed_tsc) * 1_000_000_000 / elapsed_time.as_nanos()) as u64;

    TSC_FREQUENCY.store(frequency, Ordering::Relaxed);
}

#[inline(always)]
pub fn rdtsc() -> u64 {
    let low: u32;
    let high: u32;

    unsafe {
        asm!(
            "lfence",
            "rdtsc",
            "lfence",
            out("eax") low,
            out("edx") high,
            options(nostack, preserves_flags),
        );
    }

    (u64::from(high) << 32) | u64::from(low)
}

#[macro_export]
macro_rules! measure {
    ($expression:expr) => {{
        let start = $crate::profiling::rdtsc();

        let result = $expression;

        let elapsed = $crate::profiling::rdtsc() - start;
        let duration = $crate::profiling::ticks_to_duration(elapsed);

        $crate::println!("{} [{:?}]", elapsed, duration);

        result
    }};

    ($prefix:expr, $expression:expr) => {{
        let start = $crate::profiling::rdtsc();

        let result = $expression;

        let elapsed = $crate::profiling::rdtsc() - start;
        let duration = $crate::profiling::ticks_to_duration(elapsed);

        $crate::println!("{}: {} [{:?}]", $prefix, elapsed, duration);

        result
    }};
}

pub fn ticks_to_duration(ticks: u64) -> Duration {
    let frequency = TSC_FREQUENCY.load(Ordering::Relaxed);
    let nanoseconds = u128::from(ticks) * 1_000_000_000 / u128::from(frequency);

    Duration::from_nanos(nanoseconds as u64)
}
