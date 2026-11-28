#!/usr/bin/env python3
"""Independently validate complete-round audit statistics and sub-100% estimates.

This checks empirical evidence with uncertainty, not an exact mathematical
upper bound or identity with the proprietary original. Calibration pilots do
not qualify: admission requires a separate 100M/5M-per-buy audit by default.
"""
import argparse
from fractions import Fraction
import hashlib
import json
import math
from pathlib import Path
import statistics

ROOT = Path(__file__).resolve().parents[1]
POLICIES = {'base': 1, 'buy_train': 80, 'buy_duel': 200, 'buy_dead': 400}


def require(condition, message='Audit validation failed'):
    if not condition:
        raise ValueError(message)


def check(data, root=ROOT, min_base=100_000_000, min_buy=5_000_000):
    cfg = data['configuration']
    require(cfg['batches_per_policy'] == 20, 'Require 20 batches per policy')
    require(cfg['cap_base_stakes'] == 12_500, 'Wrong round cap')
    require(cfg['round_end'] == 'Base/Ready after all Intro/Summary activations and triggered features',
            'Truncated round boundary')
    fingerprints = data['compiled_source_sha256']
    for filename in ['game.rs', 'math_model.rs', 'outcome_random.rs', 'duel.rs', 'reel_motion.rs', 'math_audit.rs']:
        path = root / ('tools' if filename == 'math_audit.rs' else 'src') / filename
        require(hashlib.sha256(path.read_bytes()).hexdigest() == fingerprints[filename],
                f'Audit compiled a different source: {filename}')
    require({p['policy'] for p in data['policies']} == set(POLICIES)
            and len(data['policies']) == 4, 'Require all four policies exactly once')
    seeds = set()
    results = []
    for policy in data['policies']:
        name = policy['policy']
        cost = cfg['base_stake_cents'] * POLICIES[name]
        require(policy['paid_cost_in_base_stakes'] == POLICIES[name], 'Wrong buy denominator')
        batches = policy['batches']
        require(len(batches) == 20 and {b['batch'] for b in batches} == set(range(20)), 'Missing/duplicate batches')
        means = []
        rounds = []
        for b in batches:
            require(b['policy'] == name and b['seed'] not in seeds, 'Mixed policies or repeated seed')
            seeds.add(b['seed'])
            s = b['stats']
            n = s['paid_rounds']
            require(n > 1 and s['wager_cents'] == n * cost, 'Incorrect whole-round turnover')
            require(s['net_cents'] == s['returned_cents'] - s['wager_cents'], 'Incorrect net')
            require(sum(s['returned_cents_base_train_duel_collect_showdown']) == s['returned_cents'], 'Award sum drift')
            require(s['hit_rounds'] + s['zero_payout_rounds'] == n, 'Hit/zero counts drift')
            require(s['net_losing_rounds'] + s['break_even_rounds'] + s['net_winning_rounds'] == n, 'Net counts drift')
            require(s['small_payout_below_paid_cost_rounds'] + s['zero_payout_rounds'] == s['net_losing_rounds'], 'Small-return classification drift')
            require(s['cue_overflows'] == 0 and s['max_public_operations_per_round'] <= cfg['max_public_operations_per_round'], 'Round or cue guard failure')
            require(s['maximum_return_cents'] <= cfg['base_stake_cents'] * 12_500, 'Payout cap failure')
            variance = (Fraction(int(s['return_sum_squares_cents2'])) - Fraction(s['returned_cents']**2, n)) / ((n-1)*cost**2)
            require(math.isclose(float(variance), s['return_multiple_sample_variance'], abs_tol=1e-7), 'Incorrect sample variance')
            mean = 100*s['returned_cents']/s['wager_cents']
            require(math.isclose(mean, s['rtp_percent'], abs_tol=1e-8), 'Incorrect RTP')
            means.append(mean)
            rounds.append(n)
        require(len(set(rounds)) == 1, 'Unequal batch sizes')
        aggregate = policy['aggregate']
        sum_fields = [k for k,v in aggregate.items() if isinstance(v,int)
                      and k not in ['maximum_return_cents','max_public_operations_per_round']]
        for k in sum_fields:
            require(sum(b['stats'][k] for b in batches) == aggregate[k], f'Aggregate drift: {k}')
        require(sum(int(b['stats']['return_sum_squares_cents2']) for b in batches)
                == int(aggregate['return_sum_squares_cents2']), 'Aggregate squares drift')
        require(aggregate['paid_rounds'] >= (min_base if name == 'base' else min_buy), 'Insufficient holdout sample')
        mean = statistics.mean(means)
        se = statistics.stdev(means) / math.sqrt(20)
        lo, hi = mean-2.093024054*se, mean+2.093024054*se
        reported = policy['rtp_95_percent_batch_ci']
        require(math.isclose(lo, reported['low_percent'], abs_tol=1e-7)
                and math.isclose(hi, reported['high_percent'], abs_tol=1e-7), 'Incorrect confidence interval')
        upper99 = mean+2.860934606*se
        require(90 < mean < 100 and upper99 < 100, f'{name} is not balanced below 100% with 99% batch confidence')
        results.append({'policy':name, 'paid_rounds':aggregate['paid_rounds'], 'rtp_percent':mean,
                        'batch_95_percent_interval':[lo,hi], 'batch_99_percent_upper':upper99})
    return {'passed':True, 'scope':'Empirical local-model balance; not an exact theoretical bound or original-game identity',
            'distinct_batch_seeds':len(seeds), 'policies':results}


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('audit', type=Path)
    parser.add_argument('--output', type=Path)
    args = parser.parse_args()
    result = check(json.loads(args.audit.read_text()))
    result['audit_sha256'] = hashlib.sha256(args.audit.read_bytes()).hexdigest()
    encoded = json.dumps(result,indent=2)+'\n'
    if args.output:
        args.output.write_text(encoded)
    print(encoded,end='')
