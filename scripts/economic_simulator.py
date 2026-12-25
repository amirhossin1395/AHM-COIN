#!/usr/bin/env python3
"""Deterministic, offline economic simulator for the AHMCOIN draft tokenomics.

This tool does not connect to a blockchain, exchange, oracle, wallet, or payment
system. All amounts are model inputs, not promises or live market data.
"""
from __future__ import annotations

import argparse
import json
from dataclasses import asdict, dataclass
from decimal import Decimal, InvalidOperation, ROUND_FLOOR
from typing import Optional

D = Decimal
SECONDS_PER_DAY = D(86400)
DAYS_PER_YEAR = D(365)
INDEX_WEIGHTS = {
    "usd": D("0.05"),
    "gold": D("0.05"),
    "market": D("0.30"),
    "utility": D("0.20"),
    "reserves": D("0.20"),
    "network": D("0.10"),
    "adoption": D("0.10"),
}


def dec(value: object, field: str) -> Decimal:
    try:
        result = D(str(value))
    except (InvalidOperation, ValueError, TypeError) as exc:
        raise ValueError(f"{field} must be a valid decimal number") from exc
    if not result.is_finite():
        raise ValueError(f"{field} must be finite")
    return result


def non_negative(value: object, field: str) -> Decimal:
    result = dec(value, field)
    if result < 0:
        raise ValueError(f"{field} cannot be negative")
    return result


@dataclass(frozen=True)
class Parameters:
    initial_reference_price_toman: Decimal = D("14000")
    block_interval_seconds: int = 60
    block_reward_ahm: Decimal = D("10")
    miner_share: Decimal = D("0.80")
    validator_share: Decimal = D("0.20")
    transaction_fee_validator_share: Decimal = D("0.70")
    transaction_fee_treasury_share: Decimal = D("0.30")
    pool_fee_rate: Decimal = D("0.02")
    pool_treasury_rate: Decimal = D("0.01")
    pool_development_rate: Decimal = D("0.01")

    def validate(self) -> None:
        if self.initial_reference_price_toman <= 0:
            raise ValueError("initial reference price must be greater than zero")
        if self.block_interval_seconds <= 0:
            raise ValueError("block interval must be greater than zero")
        if self.block_reward_ahm < 0:
            raise ValueError("block reward cannot be negative")
        if self.miner_share < 0 or self.validator_share < 0:
            raise ValueError("reward shares cannot be negative")
        if self.miner_share + self.validator_share != D("1"):
            raise ValueError("miner and validator shares must total exactly 1")
        if self.transaction_fee_validator_share + self.transaction_fee_treasury_share != D("1"):
            raise ValueError("transaction-fee shares must total exactly 1")
        if self.pool_fee_rate < 0 or self.pool_treasury_rate < 0 or self.pool_development_rate < 0:
            raise ValueError("pool fee rates cannot be negative")
        if self.pool_treasury_rate + self.pool_development_rate != self.pool_fee_rate:
            raise ValueError("pool treasury + development rates must equal total pool fee rate")


@dataclass(frozen=True)
class IndexInputs:
    """Each input is an index level where 100 means unchanged from its baseline.

    reserves=None means no independently verified reserve data is available;
    in that case the full weighted index is deliberately reported unavailable.
    """
    usd: Decimal = D("100")
    gold: Decimal = D("100")
    market: Decimal = D("100")
    utility: Decimal = D("100")
    reserves: Optional[Decimal] = D("100")
    network: Decimal = D("100")
    adoption: Decimal = D("100")

    def validate(self) -> None:
        for name in INDEX_WEIGHTS:
            value = getattr(self, name)
            if value is None:
                if name == "reserves":
                    continue
                raise ValueError(f"{name} index is required")
            if dec(value, f"{name} index") < 0:
                raise ValueError(f"{name} index cannot be negative")


def weighted_index(inputs: IndexInputs) -> Optional[Decimal]:
    inputs.validate()
    if inputs.reserves is None:
        return None
    return sum((INDEX_WEIGHTS[k] * getattr(inputs, k) for k in INDEX_WEIGHTS), D("0"))


def blocks_in_period(seconds: int, interval_seconds: int) -> int:
    if seconds < 0 or interval_seconds <= 0:
        raise ValueError("seconds must be non-negative and interval must be positive")
    return int(D(seconds) / D(interval_seconds))


def simulate(
    params: Parameters,
    circulating_supply_ahm: Decimal = D("0"),
    transaction_fees_per_day_ahm: Decimal = D("0"),
    index_inputs: IndexInputs = IndexInputs(),
) -> dict:
    params.validate()
    supply = non_negative(circulating_supply_ahm, "circulating supply")
    daily_fees = non_negative(transaction_fees_per_day_ahm, "daily transaction fees")
    index = weighted_index(index_inputs)

    blocks_day = blocks_in_period(86400, params.block_interval_seconds)
    blocks_year = blocks_in_period(86400 * 365, params.block_interval_seconds)
    gross_day = D(blocks_day) * params.block_reward_ahm
    gross_year = D(blocks_year) * params.block_reward_ahm

    miner_day = gross_day * params.miner_share
    validator_day = gross_day * params.validator_share
    miner_year = gross_year * params.miner_share
    validator_year = gross_year * params.validator_share

    fee_validator_day = daily_fees * params.transaction_fee_validator_share
    fee_treasury_day = daily_fees * params.transaction_fee_treasury_share
    pool_fee_day = miner_day * params.pool_fee_rate
    pool_treasury_day = miner_day * params.pool_treasury_rate
    pool_development_day = miner_day * params.pool_development_rate
    net_pool_miner_day = miner_day - pool_fee_day

    annual_issuance = gross_year
    inflation_pct = (annual_issuance / supply * D("100")) if supply > 0 else None
    reference_price = (
        params.initial_reference_price_toman * index / D("100")
        if index is not None else None
    )

    return {
        "status": "complete" if index is not None else "incomplete_missing_verified_reserves",
        "assumptions": {
            "seconds_per_day": 86400,
            "days_per_year": 365,
            "block_count_uses_floor": True,
            "index_inputs_are_levels_with_100_as_baseline": True,
            "reference_price_is_not_a_market_quote_or_redemption_promise": True,
            "supply_policy": "uncapped_infinite_lifetime_supply",
            "hard_maximum_supply": None,
            "issuance_rate_policy": "must_be_protocol_defined_and_transparent",
        },
        "blocks": {"per_day": blocks_day, "per_365_day_year": blocks_year},
        "issuance_ahm": {
            "gross_per_day": str(gross_day),
            "gross_per_year": str(gross_year),
            "miners_per_day": str(miner_day),
            "validators_per_day": str(validator_day),
            "miners_per_year": str(miner_year),
            "validators_per_year": str(validator_year),
        },
        "transaction_fees_ahm_per_day": {
            "input": str(daily_fees),
            "validators": str(fee_validator_day),
            "treasury": str(fee_treasury_day),
        },
        "pool_example_ahm_per_day": {
            "gross_miner_rewards_assumed_in_pool": str(miner_day),
            "pool_fee_total": str(pool_fee_day),
            "treasury_allocation": str(pool_treasury_day),
            "development_allocation": str(pool_development_day),
            "net_to_pool_miners": str(net_pool_miner_day),
            "note": "Illustrative assumption that all daily miner rewards pass through a pool.",
        },
        "circulating_supply_ahm": str(supply),
        "annual_issuance_inflation_percent": str(inflation_pct) if inflation_pct is not None else None,
        "valuation_index": str(index) if index is not None else None,
        "reference_price_toman": str(reference_price) if reference_price is not None else None,
        "index_inputs": {
            k: (str(getattr(index_inputs, k)) if getattr(index_inputs, k) is not None else None)
            for k in INDEX_WEIGHTS
        },
        "index_weights": {k: str(v) for k, v in INDEX_WEIGHTS.items()},
        "warnings": [
            "The 5% USD and 5% gold weights are index weights, not a 5% volatility limit.",
            "A weighted index cannot force exchange prices to follow it.",
            "No reserve value may be included unless independently verified.",
            "AHMCOIN has no hard lifetime supply cap; the emission schedule still requires protocol specification and inflation stress tests.",
            "This simulator is not financial, legal, tax, or Sharia certification.",
        ],
    }


def _parser() -> argparse.ArgumentParser:
    p = argparse.ArgumentParser(description="Offline AHMCOIN economic simulator")
    p.add_argument("--supply", default="0", help="current circulating supply in AHM")
    p.add_argument("--daily-fees", default="0", help="daily transaction fees collected in AHM")
    p.add_argument("--usd-index", default="100")
    p.add_argument("--gold-index", default="100")
    p.add_argument("--market-index", default="100")
    p.add_argument("--utility-index", default="100")
    p.add_argument("--reserves-index", default="100",
                   help="use 'missing' when no independently audited reserves exist")
    p.add_argument("--network-index", default="100")
    p.add_argument("--adoption-index", default="100")
    p.add_argument("--json", action="store_true", help="emit JSON (default output is also JSON)")
    return p


def main() -> None:
    args = _parser().parse_args()
    reserves = None if args.reserves_index.lower() == "missing" else dec(args.reserves_index, "reserves index")
    inputs = IndexInputs(
        usd=dec(args.usd_index, "USD index"),
        gold=dec(args.gold_index, "gold index"),
        market=dec(args.market_index, "market index"),
        utility=dec(args.utility_index, "utility index"),
        reserves=reserves,
        network=dec(args.network_index, "network index"),
        adoption=dec(args.adoption_index, "adoption index"),
    )
    result = simulate(
        Parameters(),
        circulating_supply_ahm=dec(args.supply, "supply"),
        transaction_fees_per_day_ahm=dec(args.daily_fees, "daily fees"),
        index_inputs=inputs,
    )
    print(json.dumps(result, indent=2, ensure_ascii=False))


if __name__ == "__main__":
    main()
