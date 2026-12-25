# AHMCOIN Consensus Protocol — Design Record (Draft)

**Status:** design constraints and unresolved decisions only. No production consensus is implemented.
**Version:** 0.1-draft | **Copyright:** C-2026

## Purpose and boundary

This document defines decisions required before implementing network consensus. It does not activate an algorithm, define mainnet genesis, or turn the current local chain into a public blockchain.

The project preference is unlimited lifetime supply: no fixed maximum-supply constant. This does not authorize arbitrary minting. Every unit issued must follow deterministic, versioned consensus rules. The discussed 10 AHM per 60-second target block and 80/20 miner/validator reward split remain proposals, not active rules.

The current Rust ChainState validates sequential height, parent hash, increasing timestamp, producer address, and signed transaction execution. It computes a versioned SHA-256 block hash and replays append-only history. It does not validate proof-of-work, stake attestations, subsidy, difficulty, chain weight, finality, fork choice, or reorganization. A hash function and local block executor are not consensus.

## Consensus family — not selected

| Candidate | Security basis | Principal risks |
|---|---|---|
| Proof of Work | Costly computation and cumulative valid work | Hash-power concentration, energy use, selfish mining, 51% attacks, difficulty design |
| Proof of Stake | Economically bonded validator participation | Long-range attacks, validator concentration, slashing fairness, weak-subjectivity assumptions |
| Hybrid PoW + PoS | Work plus validator attestations | More complex safety/liveness analysis and interacting failure modes |

No candidate is approved. Do not implement mining, validator rewards, or chain-weight rules as final until this decision is reviewed.

## Mandatory invariants

1. Deterministic state transition on every conforming node.
2. No hidden minting; issuance only through published block rules.
3. No fixed lifetime cap, but transparent and bounded per-block/annualized issuance.
4. No floating-point arithmetic in consensus; use checked integer or specified fixed-point arithmetic.
5. Invalid block execution cannot partially mutate canonical state.
6. Separate versioned hash/signature domains for transactions, blocks, handshakes, and proofs.
7. Replay protection must bind chain ID, protocol version, nonce, and fork/version domain where applicable.
8. Explicit bounds for block bytes, transaction count, message size, and verification cost.
9. Timestamps are validated inputs, never a substitute for consensus weight.
10. Upgrade activation, compatibility, and rollback rules must be public and testable.

## Canonical block format

Consensus must use a versioned binary encoding, not JSON serialization. Define fixed integer widths and byte order, canonical length prefixes, strict field bounds, and reject duplicate/non-canonical encodings.

A future header must define: protocol/header version; chain ID and genesis/checkpoint domain; height and parent hash; timestamp and drift/median-time rule; transaction commitment root; optional state root; consensus proof fields; producer identity and reward destination; and upgrade flags. Any incompatible format requires a new domain/version and golden vectors. The current AHMCOIN_BLOCK_V1 encoder is only a local prototype.

## Fork choice and reorganization

Do not choose a chain by block count alone. The selected consensus must define:
- objective per-block and cumulative chain weight with overflow protection;
- deterministic tie-breaking;
- full validation of candidate branches from a common ancestor;
- maximum reorganization depth and finality constraints;
- rollback of balances, nonces, treasury, and replay protection;
- atomic replay of the winning branch;
- mempool reconciliation after reorganization;
- safe behavior when no candidate is sufficiently trusted or validated.

Never trust a peer's advertised height or work claim without verifying blocks and proofs.

## Monetary state transition

Specify subsidy issuance, fee collection/distribution, miner/validator eligibility, treasury accounting, reward maturity if needed, empty/invalid block behavior, supply accounting, and overflow protection. No emergency mint key or administrator balance-edit API is allowed. Issuance changes require a versioned upgrade, public notice, and explicit activation. Unlimited supply means no final cap, not unlimited discretionary issuance.

The 14,000-toman reference and USD/gold index are economic research only. They must not mint coins, promise redemption, or alter consensus.

## Time, difficulty, and finality

If PoW is selected, define target representation, initial target, retarget algorithm/window/clamp, timestamp median and future drift, min/max target, cumulative-work formula, and boundary/overflow vectors.

If PoS is selected, define validator snapshots and epochs, stake activation/unbonding, leader selection and entropy, quorum and safety/liveness assumptions, equivocation evidence and proportional slashing, finality, and long-range attack recovery.

If hybrid consensus is selected, analyze partitions, validator unavailability, and majority attacks across both subsystems. Hybrid does not automatically mean safer.

## Adversarial assumptions

Test malicious peers, Sybil/eclipsing, partitions and delayed messages, majority hash/voting power, censorship, clock manipulation, malformed proofs, resource-exhaustion payloads, conflicting valid branches, compromised node keys, and software supply-chain compromise. Encrypted authenticated transport is necessary for peer security but does not create consensus or prevent majority attacks.

## Required implementation gates

Before any production-ready claim, require:
- versioned protocol and genesis specification;
- deterministic state transition and canonical encoding vectors;
- proof verification and difficulty/validator-set tests;
- chain-weight and fork-choice tests;
- reorganization tests for balances, nonce, treasury, and mempool;
- property tests for supply conservation and issuance bounds;
- fuzzing of block, transaction, and network parsers;
- adversarial multi-node and partition simulations;
- crash/restart tests during block commit and reorganization;
- independent cryptography and protocol review.

## Decision log

| Decision | Status |
|---|---|
| Lifetime maximum supply | No fixed cap — project preference |
| Issuance schedule | Open; must be bounded and simulated |
| 10 AHM / 60 seconds | Proposal only |
| 80/20 miner/validator split | Proposal only |
| Consensus family | Not selected |
| Difficulty / validator set | Not designed |
| Fork choice | Not implemented |
| Finality / reorganization | Not designed |
| Mainnet genesis | Not defined |

**Release statement:** This draft is not consensus code, an audit, an investment offer, or launch approval. The Rust chain remains an experimental local ledger. Do not mine, stake, promise a stable price, or accept real funds on this basis.
