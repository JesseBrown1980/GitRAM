//! Integer-only admission arithmetic. Caller must supply complete live occupancy,
 //! including queued reservations and all unmanaged jobs; no network side effects.
#![forbid(unsafe_code)]
pub const LIMIT: u32 = 20;
pub const QUOTAS: [u32; 5] = [8, 4, 4, 2, 2];

pub fn available(occupied: [u32; 5], unmanaged: u32, lane: usize) -> Option<u32> {
    let quota = *QUOTAS.get(lane)?;
    let total = occupied.iter().try_fold(unmanaged, |sum, n| sum.checked_add(*n))?;
    Some(quota.saturating_sub(occupied[lane]).min(LIMIT.saturating_sub(total)))
}

pub fn admit(occupied: [u32; 5], unmanaged: u32, lane: usize, requested: u32) -> bool {
    requested != 0 && available(occupied, unmanaged, lane).is_some_and(|n| requested <= n)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_allocation() {
        assert_eq!(QUOTAS.iter().sum::<u32>(), LIMIT);
        assert!(admit([0; 5], 0, 0, 8));
        assert!(!admit([0; 5], 0, 0, 9));
        assert!(admit([8, 4, 4, 2, 0], 0, 4, 2));
        assert!(!admit([8, 4, 4, 2, 2], 0, 4, 1));
    }

    #[test]
    fn reserve_and_fail_closed() {
        assert_eq!(available([8, 4, 4, 0, 0], 3, 3), Some(1));
        assert_eq!(available([16, 0, 0, 0, 0], 0, 0), Some(0));
        assert_eq!(available([16, 0, 0, 0, 0], 4, 4), Some(0));
        assert_eq!(available([u32::MAX, 1, 0, 0, 0], 0, 4), None);
        assert_eq!(available([0; 5], 0, 5), None);
        assert!(!admit([0; 5], 0, 0, 0));
    }
}
