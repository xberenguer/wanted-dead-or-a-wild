#!/usr/bin/env python3
"""Protect balance admission against wrong samples, denominators and provenance."""
import copy
import json
from pathlib import Path
import unittest
import check_math_balance as checker
from train_expectation import rtp


class BalanceAdmission(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.data = json.loads((checker.ROOT / 'docs/math-balance-2026-11-28.json').read_text())

    def reject(self, mutate):
        data = copy.deepcopy(self.data)
        mutate(data)
        with self.assertRaises((ValueError, KeyError)):
            checker.check(data)

    def test_complete_fresh_audit_qualifies(self):
        self.assertTrue(checker.check(self.data)['passed'])

    def test_substituted_model_source_is_rejected(self):
        self.reject(lambda d: d['compiled_source_sha256'].__setitem__('math_model.rs', '0'*64))

    def test_buy_denominator_cannot_be_replaced_with_base_stake(self):
        self.reject(lambda d: d['policies'][1].__setitem__('paid_cost_in_base_stakes', 1))

    def test_incomplete_policy_coverage_is_rejected(self):
        self.reject(lambda d: d['policies'].pop())

    def test_reused_batch_seed_is_rejected(self):
        self.reject(lambda d: d['policies'][1]['batches'][0].__setitem__('seed', d['policies'][0]['batches'][0]['seed']))

    def test_small_calibration_pilot_does_not_qualify(self):
        self.reject(lambda d: d['policies'][0]['aggregate'].__setitem__('paid_rounds', 1000))

    def test_reported_interval_cannot_hide_uncertainty(self):
        self.reject(lambda d: d['policies'][0]['rtp_95_percent_batch_ci'].__setitem__('high_percent', 99.0))

    def test_altered_payout_or_variance_is_rejected(self):
        self.reject(lambda d: d['policies'][0]['batches'][0]['stats'].__setitem__('returned_cents', 1))
        self.reject(lambda d: d['policies'][0]['batches'][0]['stats'].__setitem__('return_sum_squares_cents2', '1'))

    def test_awards_cannot_be_dropped_from_paid_round(self):
        self.reject(lambda d: d['policies'][0]['batches'][0]['stats']['returned_cents_base_train_duel_collect_showdown'].__setitem__(4, 0))

    def test_independent_train_expectation_retains_nontrivial_edge_cases(self):
        self.assertGreater(rtp(0), 0)  # Ordinary matching symbols still pay.
        self.assertEqual(rtp(10_000), 3750)  # 10 * 15 * 20 / 80 * 100.
        self.assertAlmostEqual(float(rtp(602)), 96.35018904736701, places=10)
        self.assertLess(rtp(602), 100)
        self.assertGreater(rtp(603), rtp(602))


if __name__ == '__main__':
    unittest.main()
