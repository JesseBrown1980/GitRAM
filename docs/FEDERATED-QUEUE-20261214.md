# GitRAM federation — 20-slot queue policy

Status: proposed admission policy and pinned cancellation candidate inventory; not yet an active cross-repository controller. Existing GitHub Actions runs are not reordered by this commit.

| Lane | Job slots | Matrix max-parallel for new primary lane |
|---|---:|---:|
| 4D Yang–Mills | 8 | 8 |
| Finite Yang–Mills | 4 | 4 |
| P-NP | 4 | 4 |
| Asolaria / compression | 2 | 2 |
| Independent verification / fan-in | 2 | 2 |
| Total | 20 | |

These are job slots, not workflow slots. A job that has been admitted but is still queued counts against the admission budget. One workflow may have several jobs. A controller job hosted on GitHub also consumes a slot; prefer an external single-writer controller. Do not count a completed job against the budget. Unmanaged jobs or jobs outside the visible inventory must reduce the available capacity. No assumptions about the user's actual plan or registered runners are made.

## Existing queue snapshot, 2026-12-14

At inspection, 4D Yang–Mills returned 129 queued runs, finite Yang–Mills 21, P-NP 5, GitRAM 0 (155 total, not a count of individual jobs). CIPC166 was previously observed with three running cells; preserve its completed cells and fan-in. P-NP had two individually confirmed running native acceptance jobs. The API's aggregate in-progress counts were inconsistent; do not treat those aggregates as global capacity.

| Lane | Current mathematical work | Admission order |
|---|---|---|
| 4D | CIPC166 active; #206 remaining acceptance; CIPC170/171 combined-head verification; CIPC172; CIPC173 | finish active cells and fan-in, then combined-head checks and full latest-field replay |
| Finite | SU2 Wilson parity/strip #362; docs #360 | unique spectral math first, then current-head gates |
| P-NP | mandatory native acceptance; CIPC254 | finish existing active source replay, then review current main and CIPC254 |
| Asolaria/compression | allocation reserved | no new experiment admitted until inventory confirmed |
| Verification | fan-in and necessary checks | reserve capacity for checkpoint sealing |

CIPC172 already has 16 queued matrix cells; it cannot be reduced to 8 by editing a live run. Keep it intact; apply the new limit to a future execution only after current acceptance or explicit checkpoint-preserving migration. GitHub has no general queue reordering API. The 20-slot policy cannot be guaranteed while independent push/PR triggers remain unrestricted.

## Safe cancellation candidates

The pinned TSV lists 24 generic CI runs (15 continuum, 9 finite) with a matching workflow ID, event, branch, and newer descendant head. Five source comparisons confirmed the successor contains the older history. Unique CIPC mathematical runs, completed jobs, and P-NP source revisions are excluded. This is not a claim that old mathematical results are superseded.

`bash scripts/reconcile-queue.sh` is a dry run; `bash scripts/reconcile-queue.sh --apply` requests cancellations only after rechecking old and replacement run metadata, exact current head, ancestry, generic workflow allowlist, all job states, and zero artifacts. It never cancels running or completed work intentionally. There is an unavoidable API race between the final check and cancellation request; run in a controlled maintenance window. A cancellation request is not proof of cancellation. Inspect the final GitHub state before counting freed slots.

GitHub Actions write access is required in each target repository. Do not put credentials in this repository. The controller does not bypass branch protection, rerun gates, or dispatch workloads.

## Admission migration

Future GitRAM lanes should use explicit admissions from one controller, exact SHA inputs, per-lane matrix max-parallel limits, checkpoint artifacts, and strict all-cell fan-in. Required branch protection gates remain intact. Automatic triggers must be audited and migrated before claiming global enforcement. A static allocation table alone is not global scheduling.

Native Rust arithmetic helper: `rustc +1.81.0 --edition 2021 --test scheduler/slot_budget.rs -o slot-budget-test`; run the resulting test executable. It verifies allocation arithmetic only, not GitHub permissions or global scheduling.
