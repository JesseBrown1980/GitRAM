//! GitRAM v2: deterministic, side-effect-free planning primitives.
//! A trusted external controller must supply live occupancy and reserve before dispatch.
#![forbid(unsafe_code)]

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

pub const SLOTS: u32 = 20;
pub const QUOTAS: [u32; 5] = [8, 4, 4, 2, 2];
pub const VERIFIER: usize = 4;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Admission {
    Fixed,
    Elastic,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    Overflow,
    BadInput,
    DuplicateUnit,
    Incomplete,
    WrongIdentity,
    ConflictingOutput,
}

/// Return *new* reservations, never a cancellation or a dispatch.
/// All occupancy includes queued reservations and unmanaged running jobs.
/// The verifier reservation is never lent to a computation lane.
pub fn admit(
    occupied: [u32; 5],
    demand: [u32; 5],
    unmanaged: u32,
    cursor: usize,
    mode: Admission,
) -> Result<[u32; 5], Error> {
    if cursor >= VERIFIER {
        return Err(Error::BadInput);
    }
    let total = occupied.iter().try_fold(unmanaged, |s, &v| {
        s.checked_add(v).ok_or(Error::Overflow)
    })?;
    let mut free = SLOTS.saturating_sub(total);
    let mut grants = [0; 5];
    grants[VERIFIER] = free
        .min(demand[VERIFIER])
        .min(QUOTAS[VERIFIER].saturating_sub(occupied[VERIFIER]));
    free -= grants[VERIFIER];
    let held = QUOTAS[VERIFIER]
        .saturating_sub(occupied[VERIFIER])
        .saturating_sub(grants[VERIFIER]);
    free = free.saturating_sub(held);
    // Round-robin one slot at a time within each guaranteed allocation.
    for _ in 0..SLOTS {
        let mut progress = false;
        for offset in 0..VERIFIER {
            let lane = (cursor + offset) % VERIFIER;
            if free > 0 && grants[lane] < demand[lane]
                && grants[lane] < QUOTAS[lane].saturating_sub(occupied[lane])
            {
                grants[lane] += 1;
                free -= 1;
                progress = true;
            }
        }
        if !progress {
            break;
        }
    }
    // Work-conserving loans to active computation lanes; nonpreemptive.
    if mode == Admission::Elastic {
        for _ in 0..SLOTS {
            let mut progress = false;
            for offset in 0..VERIFIER {
                let lane = (cursor + offset) % VERIFIER;
                if free > 0 && grants[lane] < demand[lane] {
                    grants[lane] += 1;
                    free -= 1;
                    progress = true;
                }
            }
            if !progress {
                break;
            }
        }
    }
    Ok(grants)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Unit {
    pub id: u64,
    pub cost: u64,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Batch {
    pub units: Vec<Unit>,
    pub cost: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Partition {
    /// Independent tasks: longest estimated processing time first.
    Balanced,
    /// Contiguous ordered slices; no interleaving within a batch.
    Ordered,
}

/// The costs are integer estimates, not measured wall time or a guarantee.
/// Ordered mode preserves contiguous input order, but does not imply that
/// dependencies between batches can execute in parallel.
pub fn partition(units: &[Unit], cells: usize, mode: Partition) -> Result<Vec<Batch>, Error> {
    if cells == 0 || units.is_empty() || units.iter().any(|u| u.cost == 0) {
        return Err(Error::BadInput);
    }
    let unique: BTreeSet<_> = units.iter().map(|u| u.id).collect();
    if unique.len() != units.len() {
        return Err(Error::DuplicateUnit);
    }
    let count = cells.min(units.len());
    let mut batches = vec![Batch::default(); count];
    let mut ordered = units.to_vec();
    if mode == Partition::Balanced {
        ordered.sort_by_key(|u| (Reverse(u.cost), u.id));
    }
    for (i, unit) in ordered.into_iter().enumerate() {
        let idx = match mode {
            Partition::Balanced => batches.iter().enumerate()
                .min_by_key(|(j, b)| (b.cost, *j)).ok_or(Error::BadInput)?.0,
            Partition::Ordered => {
                // Equal-sized contiguous batches, distributed remainder first.
                let q = units.len() / count;
                let r = units.len() % count;
                let split = (q + 1).checked_mul(r).ok_or(Error::Overflow)?;
                if i < split { i / (q + 1) } else { r + (i - split) / q }
            }
        };
        let b = &mut batches[idx];
        b.cost = b.cost.checked_add(unit.cost).ok_or(Error::Overflow)?;
        b.units.push(unit);
    }
    Ok(batches)
}

/// Number of nodes in each deterministic k-ary fan-in level, leaves first.
/// The caller must verify each child's identity and coverage, not just counts.
pub fn reduction_levels(leaves: usize, arity: usize) -> Result<Vec<usize>, Error> {
    if leaves == 0 || arity < 2 {
        return Err(Error::BadInput);
    }
    let mut levels = vec![leaves];
    let mut remaining = leaves;
    while remaining > 1 {
        remaining = remaining.div_ceil(arity);
        levels.push(remaining);
    }
    Ok(levels)
}

/// SHA-256 values must be computed from canonical bytes by a trusted adapter.
/// No cryptographic validation or disk/network I/O is performed here.
pub type Digest = [u8; 32];

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct WorkKey {
    pub namespace: Digest,
    pub source: Digest,
    pub input: Digest,
    pub contract: Digest,
    pub toolchain: Digest,
    pub algorithm: Digest,
    pub unit: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Receipt {
    pub key: WorkKey,
    pub output: Digest,
}

/// A matching identity is a *candidate* for reuse, never an acceptance decision.
/// The adapter must authenticate the bytes, provenance and owning check.
pub fn reuse_candidate(expected: WorkKey, receipt: Receipt) -> bool {
    expected == receipt.key
}

/// Metadata-only coverage check. Reject unexpected, missing, duplicated or
/// conflicting receipts. Caller must independently verify the underlying bytes,
/// source provenance and owning acceptance gates before any mathematical seal.
pub fn coverage(expected: &[WorkKey], receipts: &[Receipt]) -> Result<(), Error> {
    if expected.is_empty() {
        return Err(Error::BadInput);
    }
    let keys: BTreeSet<_> = expected.iter().copied().collect();
    if keys.len() != expected.len() {
        return Err(Error::DuplicateUnit);
    }
    let mut seen = BTreeMap::new();
    for receipt in receipts {
        if !keys.contains(&receipt.key) {
            return Err(Error::WrongIdentity);
        }
        if let Some(old) = seen.insert(receipt.key, receipt.output) {
            return Err(if old == receipt.output {
                Error::DuplicateUnit
            } else {
                Error::ConflictingOutput
            });
        }
    }
    if seen.len() != keys.len() {
        return Err(Error::Incomplete);
    }
    Ok(())
}
