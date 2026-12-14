use gitram_fabric::*;

#[test]
fn fixed_elastic_and_reserved() {
    let demand = [20, 0, 0, 0, 0];
    assert_eq!(admit([0; 5], demand, 0, 0, Admission::Fixed), Ok([8, 0, 0, 0, 0]));
    assert_eq!(admit([0; 5], demand, 0, 0, Admission::Elastic), Ok([18, 0, 0, 0, 0]));
    assert_eq!(admit([0; 5], [20; 5], 0, 0, Admission::Elastic), Ok(QUOTAS));
    assert_eq!(admit([18, 0, 0, 0, 0], [0, 0, 0, 0, 2], 0, 0, Admission::Elastic), Ok([0, 0, 0, 0, 2]));
    assert_eq!(admit([0; 5], [20; 5], 20, 0, Admission::Elastic), Ok([0; 5]));
    assert_eq!(admit([u32::MAX, 1, 0, 0, 0], [1; 5], 0, 0, Admission::Fixed), Err(Error::Overflow));
    assert_eq!(admit([0; 5], [1; 5], 0, 4, Admission::Fixed), Err(Error::BadInput));
}

#[test]
fn bounded_exhaustive_admission() {
    for a in 0..=9 {
        for b in 0..=5 {
            for c in 0..=5 {
                for d in 0..=3 {
                    for v in 0..=3 {
                        let occupied = [a, b, c, d, v];
                        let total: u32 = occupied.iter().sum();
                        for unmanaged in [0, 1, 5, 20] {
                            for mode in [Admission::Fixed, Admission::Elastic] {
                                let g = admit(occupied, [20; 5], unmanaged, 1, mode).unwrap();
                                let new: u32 = g.iter().sum();
                                assert!(new <= SLOTS.saturating_sub(total + unmanaged));
                                assert!(g[VERIFIER] <= QUOTAS[VERIFIER].saturating_sub(v));
                                if mode == Admission::Fixed {
                                    for (i, &n) in g.iter().enumerate() {
                                        assert!(n <= QUOTAS[i].saturating_sub(occupied[i]));
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn partition_and_reduction() {
    let units: Vec<_> = [9, 8, 7, 6, 5, 4, 3, 2, 1].into_iter()
        .enumerate().map(|(id, cost)| Unit { id: id as u64, cost }).collect();
    let b = partition(&units, 3, Partition::Balanced).unwrap();
    assert_eq!(b.iter().map(|x| x.cost).collect::<Vec<_>>(), vec![16, 15, 14]);
    let o = partition(&units, 3, Partition::Ordered).unwrap();
    assert_eq!(o.iter().flat_map(|b| b.units.iter().copied()).collect::<Vec<_>>(), units);
    assert_eq!(o.iter().map(|x| x.cost).collect::<Vec<_>>(), vec![24, 15, 6]);
    assert_eq!(reduction_levels(96, 4), Ok(vec![96, 24, 6, 2, 1]));
    assert_eq!(reduction_levels(27, 3), Ok(vec![27, 9, 3, 1]));
    assert_eq!(reduction_levels(0, 3), Err(Error::BadInput));
    assert_eq!(partition(&[units[0], units[0]], 2, Partition::Balanced), Err(Error::DuplicateUnit));
    assert_eq!(partition(&[Unit { id: 0, cost: u64::MAX }, Unit { id: 1, cost: 1 }], 1, Partition::Balanced), Err(Error::Overflow));
}

fn key(unit: u64) -> WorkKey {
    WorkKey { namespace: [1; 32], source: [2; 32], input: [3; 32], contract: [4; 32],
        toolchain: [5; 32], algorithm: [6; 32], unit }
}

#[test]
fn identity_and_negative_controls() {
    let a = Receipt { key: key(1), output: [7; 32] };
    let b = Receipt { key: key(2), output: [8; 32] };
    assert!(reuse_candidate(key(1), a));
    assert!(!reuse_candidate(WorkKey { input: [9; 32], ..key(1) }, a));
    assert!(!reuse_candidate(WorkKey { source: [9; 32], ..key(1) }, a));
    assert!(!reuse_candidate(WorkKey { contract: [9; 32], ..key(1) }, a));
    assert!(!reuse_candidate(WorkKey { algorithm: [9; 32], ..key(1) }, a));
    assert!(!reuse_candidate(WorkKey { toolchain: [9; 32], ..key(1) }, a));
    assert!(!reuse_candidate(WorkKey { namespace: [9; 32], ..key(1) }, a));
    assert_eq!(coverage(&[key(1), key(2)], &[b, a]), Ok(()));
    assert_eq!(coverage(&[key(1), key(2)], &[a]), Err(Error::Incomplete));
    assert_eq!(coverage(&[key(1), key(2)], &[a, a]), Err(Error::DuplicateUnit));
    assert_eq!(coverage(&[key(1), key(2)], &[a, Receipt { output: [9; 32], ..a }]), Err(Error::ConflictingOutput));
    assert_eq!(coverage(&[key(1)], &[b]), Err(Error::WrongIdentity));
}
