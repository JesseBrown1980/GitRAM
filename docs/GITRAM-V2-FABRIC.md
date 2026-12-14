# GitRAM 2 — adaptive execution fabric with HEB-C / Hilbra / HTTP-0

Status: source-pinned integration prototype. No live global scheduler, remote federation, cache service, or speedup is claimed.

## Five cooperating layers

- HEB-C: actual reversible integer/trit kernel, not a simulated replacement. Use only the kernel appropriate to the project; general mathematical jobs do not become HEB-C physics by association.
- Hilbra: full SHA-256 canonical identity and owner-governed discovery. The Brown-Hilbert placement, peer grants and remote HMAC transport remain upstream obligations; the prototype uses the full SHA join key and exact public policy oracle.
- HBI/HBP: original canonical codec, HBI byte offsets, full SHA anchors and append-only receipt chain, json=0.
- HTTP-0: original native HEB-C loopback portal plus a new scoped read-only route prototype for GitRAM synthetic receipt data. No JS, no Node, no remote write routes.
- GitRAM: task partition, admission, checkpoints, reuse candidates and hierarchical all-or-nothing fan-in.

## Source pins (2026-12-14)

| Source | Commit | Interface |
|---|---|---|
| [HEB-C and HTTP-0](https://github.com/JesseBrown1980/qoled-internet-HEB-C-revisted-HTTP---free-0-hbi-hbp-sha-sh-hash/tree/06bcd697a011ebd2a4696220803a1a261f643d22) | 06bcd697a011ebd2a4696220803a1a261f643d22 | Original hebc library, synthetic 24 cubed D3Q27 state, forward/backward, invariants, server::handle_client |
| [Hilbra](https://github.com/JesseBrown1980/Hilbra/tree/a26045022ba084951a7cb047a58b80ec84c446eb) | a26045022ba084951a7cb047a58b80ec84c446eb | SPEC/federation-protocol.md; exact policy-oracle/pii-fragments.txt |
| [HBI/HBP](https://github.com/JesseBrown1980/asolaria-hbi-hbp/tree/b034fde202196553eff8187e0f3465a88f03fdc6) | b034fde202196553eff8187e0f3465a88f03fdc6 | sha256, sha256_hex, agt, encode_row, parse_row, IdxPointer, ReceiptChain, verify_chain |

The hosted test checks out exact commits, builds original crates, and links them with the new GitRAM planning crate. No upstream repository is edited by this PR.

## Configurable execution strategies

| Strategy | Use | Prototype status |
|---|---|---|
| DIRECT | Small native checks | One batch |
| GRID | Independent matrix or SAT branches | Cost-balanced partition |
| STREAM | Ordered corpus slices | Contiguous partitions; stateful streaming adapter pending |
| REUSE | Exact invariant matrices, messages, frozen functions | Identity candidate and exact coverage; persistent authenticated store pending |
| TREE | Large certificate collections | Hierarchical fan-in level plan; mathematical reducer pending |
| DUET | Independent source reconstruction | Proposed independent verifier adapter |
| DAG | P-NP dependency messages | Proposed readiness/graph adapter |

Use combinations: 4D Yang–Mills REUSE+GRID+TREE+DUET (field-dependent pieces never silently reused); finite Yang–Mills GRID+REUSE+DUET; P-NP DAG+GRID+REUSE; compression STREAM+GRID+REUSE (byte-exact restoration); Asolaria HEB-C GRID+TREE (integer invariant and reverse checks). Local and hosted backends can share immutable receipts, not mutable state. No project is migrated automatically.

## Admission

Fixed: 8/4/4/2 computation slots and 2 verification slots. Elastic: lend idle computation slots round-robin after nominal quotas, never lend the verifier reserve. One active computation lane can receive 18 slots if the inventory is empty. A loan is nonpreemptive; no claim of instantaneous fairness. Full live occupancy, including reservations and unmanaged jobs, must be supplied by a single external controller. A static planner cannot enforce actual GitHub concurrency. This is separate from PR #9's live-queue reconciliation proposal.

## End-to-end acceptance target

The source-pinned native test will calculate one HEB-C forward tick and exact reversal over 373,248 trits, check five integer invariants, build a full SHA-256 work identity and HBP receipt using the original codec, verify HBI offset and chain, apply the pinned Hilbra policy to both path and body and serve only the explicitly allowlisted synthetic receipt on a loopback HTTP-0-style endpoint. It also makes a real loopback request against the original HEB-C HTTP-0 handler. Corrupt hashes, duplicate coverage, private paths/content, long digit runs, wrong HTTP method and unknown address must be rejected. The route prototype is not yet mounted in the canonical upstream server.

The short AGT address is display/index convenience only; the authoritative full digest must match the complete bytes. A hash chain is not a signature, and a keyword policy does not establish universal PII absence. No private corpus, keys, external network, or remote peer grants are used. The test receipt is scoped synthetic evidence and not an acceptance claim for any research theorem.
