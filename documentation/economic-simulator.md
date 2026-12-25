# AHMCOIN Economic Simulator

**Status:** first executable research tool; offline simulation only.  
**Version:** 0.1.0  
**Copyright:** C-2026

## What it does

The standard-library Python program in `scripts/economic_simulator.py` calculates:

- Blocks per day and per 365-day year using a 60-second target interval.
- Gross issuance and the draft 80% miner / 20% validator reward split.
- Daily transaction-fee allocation using the draft 70% validators / 30% treasury split.
- An illustrative mining-pool calculation using a 2% total pool fee, allocated 1% to treasury and 1% to development.
- Annual issuance as a percentage of a user-supplied circulating supply.
- The draft weighted valuation index and a derived **reference-only** price.

## Run locally

Requires Python 3.10+ and no third-party packages.

```bash
python -m scripts.economic_simulator
python -m scripts.economic_simulator --supply 10000000 --daily-fees 250
python -m scripts.economic_simulator --usd-index 105 --gold-index 110 --market-index 102 --utility-index 108 --reserves-index 100 --network-index 104 --adoption-index 106
python -m scripts.economic_simulator --reserves-index missing
python -m unittest discover -s tests -v
```

The output is JSON so it can later be consumed by a dashboard or API.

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
| Lifetime supply | Unlimited; no hard maximum cap |\n| Emission schedule | Must be transparent and protocol-defined |

## Weighted valuation index

`I = 0.05D + 0.05G + 0.30M + 0.20U + 0.20R + 0.10S + 0.10A`

Each input is an index level with 100 as its baseline. The seven weights total 100%. The derived reference is `14,000 × I / 100` toman.

**Important:** the 5% USD and 5% gold values are weights in an analytical index, not volatility caps, guaranteed backing, or a redemption promise. The index cannot force an exchange price to track it. If independently audited reserve data is unavailable, pass `--reserves-index missing`; the full index and reference price will then be marked unavailable rather than silently redistributing that weight.

## Model limitations and next work

- This program does not mine, validate, create blocks, sign transactions, connect to peers, query live USD/gold prices, or move money.
- The 14,000-toman starting value is a user-selected modeling assumption, not an actual market price.
- AHMCOIN is designed with an unlimited lifetime supply and no hard maximum cap. This does not mean uncontrolled issuance: the protocol must define a transparent emission schedule, publish issuance metrics, and stress-test inflation and security incentives before any production launch. The exact long-term emission curve remains a separate engineering decision.
- Pool fee figures assume all miner rewards in the example pass through a pool; real pool accounting must be modeled from actual pool contracts and shares.
- The index components require robust definitions, data provenance, manipulation resistance, independent audits, and oracle-failure handling.
- This document is not financial, legal, tax, or Sharia certification. Qualified adults and independent specialists must review any real-world deployment.

## Development status

This is the first executable component of AHMCOIN. It is not a blockchain or a production-ready economic protocol. The next engineering milestones are reproducible CI tests, a versioned economic-parameter schema, adversarial simulations, and only then a separately specified test-chain implementation.
