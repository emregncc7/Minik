/// GPU delta validation — load percentage from 100 ns tick counters.
///
/// Returns the percentage of time the GPU was busy during the sampling window,
/// rounded to the nearest whole percent (0–100), or `None` when the input is
/// unusable.
///
/// # Returns `None` when
/// * `busy` is `None` (counter unavailable)
/// * `elapsed == 0` (no time has passed — division would be undefined)
/// * `elapsed > 100_000_000` (window > 10 s — stale / wrap-around data)
///
/// # Saturation
/// If `busy > elapsed` (driver quirk / counter skew), the result is clamped to
/// `Some(100)` rather than overflowing or returning garbage.
pub fn busiest(busy: Option<u64>, elapsed: u64) -> Option<u8> {
    let busy = busy?;

    // Reject degenerate or stale windows.
    if elapsed == 0 || elapsed > 100_000_000 {
        return None;
    }

    // Saturate: busy counter may exceed elapsed due to driver rounding.
    if busy >= elapsed {
        return Some(100);
    }

    // Round-half-up: (busy*100 + elapsed/2) / elapsed.
    // Safe: busy <= elapsed <= 100_000_000, so busy*100 <= 10_000_000_000 << u64::MAX.
    let pct = (busy * 100 + elapsed / 2) / elapsed;
    Some(pct as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    // ── None paths ────────────────────────────────────────────────────────────

    #[test]
    fn none_when_busy_is_none() {
        assert_eq!(busiest(None, 1_000_000), None);
    }

    #[test]
    fn none_when_elapsed_is_zero() {
        assert_eq!(busiest(Some(0), 0), None);
    }

    #[test]
    fn none_when_elapsed_just_over_max() {
        assert_eq!(busiest(Some(0), 100_000_001), None);
    }

    #[test]
    fn none_when_elapsed_is_u64_max() {
        assert_eq!(busiest(Some(0), u64::MAX), None);
    }

    // ── Boundary: elapsed exactly at the limit is valid ──────────────────────

    #[test]
    fn some_when_elapsed_is_exactly_max() {
        // 100_000_000 ticks = 10 s — still accepted.
        assert_eq!(busiest(Some(50_000_000), 100_000_000), Some(50));
    }

    // ── Zero-load edge ────────────────────────────────────────────────────────

    #[test]
    fn zero_percent_when_busy_is_zero() {
        assert_eq!(busiest(Some(0), 1_000_000), Some(0));
    }

    #[test]
    fn zero_percent_with_minimal_elapsed() {
        assert_eq!(busiest(Some(0), 1), Some(0));
    }

    // ── 100 % / saturation ───────────────────────────────────────────────────

    #[test]
    fn hundred_percent_when_busy_equals_elapsed() {
        assert_eq!(busiest(Some(1_000_000), 1_000_000), Some(100));
    }

    #[test]
    fn saturate_when_busy_exceeds_elapsed() {
        assert_eq!(busiest(Some(2_000_000), 1_000_000), Some(100));
    }

    #[test]
    fn saturate_when_busy_is_u64_max() {
        // Must not overflow; saturation kicks in before any multiplication.
        assert_eq!(busiest(Some(u64::MAX), 100_000_000), Some(100));
    }

    // ── Rounding ─────────────────────────────────────────────────────────────

    #[test]
    fn fifty_percent_exact() {
        assert_eq!(busiest(Some(500_000), 1_000_000), Some(50));
    }

    #[test]
    fn rounds_down_below_half() {
        // 1/3 = 33.33… → 33
        assert_eq!(busiest(Some(1), 3), Some(33));
    }

    #[test]
    fn rounds_up_above_half() {
        // 2/3 = 66.66… → 67
        assert_eq!(busiest(Some(2), 3), Some(67));
    }

    #[test]
    fn rounds_up_exactly_half() {
        // 1/2 = 50.0 — already exact, but confirm formula is consistent.
        assert_eq!(busiest(Some(1), 2), Some(50));
    }

    #[test]
    fn rounding_at_half_tick_boundary() {
        // busy=3, elapsed=10 → 30 %; busy=7 → 70 %
        assert_eq!(busiest(Some(3), 10), Some(30));
        assert_eq!(busiest(Some(7), 10), Some(70));
    }

    // ── Near-100 % rounding must not exceed 100 ──────────────────────────────

    #[test]
    fn near_full_load_does_not_exceed_100() {
        // busy = elapsed - 1; with rounding this could round to 100 — that's fine
        // but must stay as u8 100, not overflow to 0.
        let elapsed = 1_000;
        let result = busiest(Some(elapsed - 1), elapsed).unwrap();
        assert!(result <= 100);
    }
}
