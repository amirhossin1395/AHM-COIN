"""Unit tests for the AHMCOIN economic simulator (Python standard library only)."""
import unittest
from decimal import Decimal as D

from scripts.economic_simulator import (
    IndexInputs, Parameters, blocks_in_period, simulate, weighted_index,
)


class EconomicSimulatorTests(unittest.TestCase):
    def test_default_block_and_issuance_math(self):
        r = simulate(Parameters())
        self.assertEqual(r["blocks"]["per_day"], 1440)
        self.assertEqual(r["blocks"]["per_365_day_year"], 525600)
        self.assertEqual(D(r["issuance_ahm"]["gross_per_day"]), D("14400"))
        self.assertEqual(D(r["issuance_ahm"]["gross_per_year"]), D("5256000"))
        self.assertEqual(D(r["issuance_ahm"]["miners_per_day"]), D("11520.00"))
        self.assertEqual(D(r["issuance_ahm"]["validators_per_day"]), D("2880.00"))

    def test_weighted_index_baseline(self):
        self.assertEqual(weighted_index(IndexInputs(reserves=D("100"))), D("100.00"))

    def test_weighted_index_uses_all_seven_weights(self):
        values = IndexInputs(
            usd=D("105"), gold=D("110"), market=D("102"),
            utility=D("108"), reserves=D("100"), network=D("104"), adoption=D("106")
        )
        self.assertEqual(weighted_index(values), D("103.95"))

    def test_default_configuration_does_not_assume_verified_reserves(self):
        r = simulate(Parameters())
        self.assertEqual(r["status"], "incomplete_missing_verified_reserves")
        self.assertIsNone(r["valuation_index"])
        self.assertIsNone(r["reference_price_toman"])

    def test_missing_reserves_disables_full_index_and_reference_price(self):
        r = simulate(Parameters(), index_inputs=IndexInputs(reserves=None))
        self.assertEqual(r["status"], "incomplete_missing_verified_reserves")
        self.assertIsNone(r["valuation_index"])
        self.assertIsNone(r["reference_price_toman"])

    def test_fee_splits(self):
        r = simulate(Parameters(), transaction_fees_per_day_ahm=D("100"))
        self.assertEqual(D(r["transaction_fees_ahm_per_day"]["validators"]), D("70.00"))
        self.assertEqual(D(r["transaction_fees_ahm_per_day"]["treasury"]), D("30.00"))

    def test_pool_fee_is_two_percent_and_split_one_percent_each(self):
        r = simulate(Parameters())
        pool = r["pool_example_ahm_per_day"]
        self.assertEqual(D(pool["pool_fee_total"]), D("230.4000"))
        self.assertEqual(D(pool["treasury_allocation"]), D("115.2000"))
        self.assertEqual(D(pool["development_allocation"]), D("115.2000"))

    def test_inflation_requires_positive_circulating_supply(self):
        self.assertIsNone(simulate(Parameters())["annual_issuance_inflation_percent"])
        r = simulate(Parameters(), circulating_supply_ahm=D("10000000"))
        self.assertEqual(D(r["annual_issuance_inflation_percent"]), D("52.56"))

    def test_bad_reward_shares_are_rejected(self):
        with self.assertRaises(ValueError):
            simulate(Parameters(miner_share=D("0.7"), validator_share=D("0.2")))


    def test_supply_policy_is_permanently_uncapped(self):
        r = simulate(Parameters())
        self.assertEqual(
            r["assumptions"]["supply_policy"],
            "uncapped_infinite_lifetime_supply",
        )
        self.assertIsNone(r["assumptions"]["hard_maximum_supply"])

    def test_block_interval_must_be_positive(self):
        with self.assertRaises(ValueError):
            blocks_in_period(86400, 0)


if __name__ == "__main__":
    unittest.main()
