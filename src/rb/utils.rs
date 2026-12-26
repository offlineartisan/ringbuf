use core::{num::NonZeroUsize, ops::Range};

pub fn assert_capacity(capacity: usize) {
    assert!(capacity > 0, "capacity must be non-zero");
    assert!(capacity <= usize::MAX / 2, "capacity exceeds usize::MAX / 2");
}

/// Checks (in debug builds only) that indices are reduced modulo `2 * capacity` and describe at most `capacity` items.
///
/// `capacity` must be already checked by [`assert_capacity`], so `2 * capacity` doesn't overflow.
pub fn debug_assert_indices(capacity: usize, read: usize, write: usize) {
    let modulus = 2 * capacity;
    debug_assert!(read < modulus && write < modulus, "indices must be less than 2 * capacity");
    debug_assert!(
        if write >= read { write - read } else { modulus - (read - write) } <= capacity,
        "indices describe more items than capacity"
    );
}

/// Returns a pair of ranges between `start` and `end` indices in a ring buffer with specific `capacity`.
///
/// `start` and `end` may be arbitrarily large, but their mathematical forward distance
/// `(end - start) mod (2 * capacity)` must be at most `capacity`.
/// Actual indices are taken modulo `capacity`.
///
/// The first range starts from `start`. If the first slice is empty then second slice is empty too.
#[inline]
pub fn ranges(capacity: NonZeroUsize, start: usize, end: usize) -> (Range<usize>, Range<usize>) {
    let cap = capacity.get();
    if cap.is_power_of_two() {
        let mask = cap - 1;
        let head_rem = start & mask;
        let tail_rem = end & mask;
        return if (start ^ end) & cap == 0 {
            (head_rem..tail_rem, 0..0)
        } else {
            (head_rem..cap, 0..tail_rem)
        };
    }
    let (head_quo, head_rem) = if start < cap {
        (0, start)
    } else if start - cap < cap {
        (1, start - cap)
    } else {
        (start / capacity, start % capacity)
    };
    let (tail_quo, tail_rem) = if end < cap {
        (0, end)
    } else if end - cap < cap {
        (1, end - cap)
    } else {
        (end / capacity, end % capacity)
    };
    if (head_quo ^ tail_quo) & 1 == 0 {
        (head_rem..tail_rem, 0..0)
    } else {
        (head_rem..cap, 0..tail_rem)
    }
}

#[cfg(test)]
mod tests {
    use super::ranges;
    use core::num::NonZeroUsize;

    fn ranges_reference(capacity: NonZeroUsize, start: usize, end: usize) -> (core::ops::Range<usize>, core::ops::Range<usize>) {
        let (head_quo, head_rem) = (start / capacity, start % capacity);
        let (tail_quo, tail_rem) = (end / capacity, end % capacity);
        if head_quo % 2 == tail_quo % 2 {
            (head_rem..tail_rem, 0..0)
        } else {
            (head_rem..capacity.get(), 0..tail_rem)
        }
    }

    #[test]
    fn large_indices() {
        let capacity = NonZeroUsize::new(1).unwrap();
        assert_eq!(ranges(capacity, usize::MAX - 1, usize::MAX), (0..1, 0..0));
        assert_eq!(ranges(capacity, usize::MAX, 0), (0..1, 0..0));
        assert_eq!(ranges(capacity, usize::MAX, usize::MAX), (0..0, 0..0));
    }

    #[test]
    fn ranges_parity_across_capacities_and_boundaries() {
        for cap in [1usize, 2, 3, 4, 5, 7, 8, 9, 15, 16, 17, 255, 256, 257] {
            let capacity = NonZeroUsize::new(cap).unwrap();
            let limit = (3 * cap + 2).min(64);
            for start in 0..=limit {
                for end in 0..=limit {
                    assert_eq!(ranges(capacity, start, end), ranges_reference(capacity, start, end));
                }
            }
        }
        for cap in [
            usize::MAX / 2 - 1,
            usize::MAX / 2,
            usize::MAX / 2 + 1,
            1usize << (usize::BITS - 1),
            usize::MAX - 1,
            usize::MAX,
        ] {
            let capacity = NonZeroUsize::new(cap).unwrap();
            let mut points = [
                0,
                1,
                cap - 1,
                cap,
                cap.saturating_add(1),
                cap.saturating_mul(2),
                usize::MAX - 1,
                usize::MAX,
            ];
            points.sort_unstable();
            for start in points {
                for end in points {
                    assert_eq!(ranges(capacity, start, end), ranges_reference(capacity, start, end));
                }
            }
        }
    }
}
