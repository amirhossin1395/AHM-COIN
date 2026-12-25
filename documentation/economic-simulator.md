# AHMCOIN Economic Simulator

**Status:** first executable research tool; offline simulation only.  
**Version:** 0.1.0  
**Copyright:** C-2026

## What it does

The standard-library Python program in `scripts/economic_simulator.py` calculates blocks per day/year, draft issuance and reward splits, transaction-fee allocation, an illustrative mining-pool fee example, annual issuance relative to a supplied circulating supply, and a draft weighted valuation index with a reference-only value.

## Run locally

Requires Python 3.10+ and no third-party packages.

```bash
python -m scripts.economic_simulator
python -m scripts.economic_simulator --supply 10000000 --daily-fees 250
python -m scripts.economic_simulator --usd-index 105 --gold-index 110 --market-index 102 --utility-index 108 --reserves-index 100 --network-index 104 --adoption-index 106
python -m scripts.economic_simulator --reserves-index missing
python -m unittest discover -s tests -v
```

## Current draft parameters

| Parameter | Draft value |
|---|---:|
| Initial reference price | 14,000 toman |
| Block target | 60 seconds |
| Block reward | 10 AHM |
| Miner / validator issuance share | 80% / 20% |
| Transaction-fee share | 70% validators / 30% treasury |
| Pool fee | 2% total |
| Pool allocation | 1% treasury / 1% development |
| Lifetime supply | Unlimited; no hard maximum cap |
| Emission schedule | Must be transparent and protocol-defined |

## Weighted valuation index

`I = 0.05D + 0.05G + 0.30M + 0.20U + 0.20R + 0.10S + 0.10A`

Each input is an index level with 100 as its baseline. The derived reference is `14,000 × I / 100` toman.

**Important:** the 5% USD and 5% gold values are weights in an analytical index, not volatility caps, guaranteed backing, or a redemption promise. The index cannot force an exchange price to track it. The default is `--reserves-index missing` because no independently audited reserves have been established. The full index and reference price therefore remain unavailable by default. Only explicitly supplied, independently verified reserve data can make the full index available; the reserve weight is never silently redistributed.

## Model limitations and next work

- This program does not mine, validate, create blocks, sign transactions, connect to peers, query live USD/gold prices, or move money.
- The 14,000-toman starting value is a user-selected modeling assumption, not an actual market price.
- AHMCOIN has an uncapped lifetime supply. This does not mean uncontrolled issuance: the protocol must define a transparent emission schedule, publish issuance metrics, and stress-test inflation and security incentives before production. The exact long-term emission curve remains undecided.
- Pool fee figures assume all miner rewards in the example pass through a pool.
- Index components require robust definitions, data provenance, manipulation resistance, independent audits, and oracle-failure handling.
- This document is not financial, legal, tax, or Sharia certification. Qualified adults and independent specialists must review any real-world deployment.

## Development status

This is an offline simulator, not a blockchain or production-ready economic protocol. The account-state prototype is a separate in-memory component and is not yet integrated with block execution. Next milestones include reproducible CI tests, a versioned economic-parameter schema, adversarial simulations, and then a separately specified test-chain implementation.
