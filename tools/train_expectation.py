#!/usr/bin/env python3
"""Exact rational Train expectation for the explicitly local independent-cell model.

Sum over the first non-Wild symbol, its matching prefix, and the competing
shorter all-Wild prefix. Linearity of expectation handles shared paylines;
independence between paylines is not assumed. No simulation seed is used.
The maximum ten-spin Train payout is 3,000 base stakes, below the round cap.
"""
from fractions import Fraction as F
import json


def rtp(wild_per_10000):
    p = F(wild_per_10000, 10_000)
    paytable = [[1, 5, 10]] * 5 + [[5, 25, 50]] * 2 + [[10, 50, 100]] * 2 + [[20, 100, 200]]
    regular = [F(13, 100)] * 5 + [F(10, 100)] * 2 + [F(6, 100)] * 2 + [F(3, 100)]
    total = F(0)
    for spin in range(1, 11):
        q = 1 - (1 - p) ** spin
        line = 20 * q ** 5
        for prob, pay in zip(regular, paytable):
            s = (1 - q) * prob
            for leading in range(5):
                alternative = paytable[-1][leading - 3] if leading >= 3 else 0
                for count in range(leading + 1, 6):
                    probability = q ** leading * s * (q + s) ** (count - leading - 1)
                    if count < 5:
                        probability *= 1 - q - s
                    value = max(alternative, pay[count - 3] if count >= 3 else 0)
                    line += probability * F(value, 10)
        total += 15 * line
    return total / 80 * 100


if __name__ == '__main__':
    import re
    from pathlib import Path
    source = (Path(__file__).resolve().parents[1] / 'src/math_model.rs').read_text()
    chance = int(re.search(r'TRAIN_WILD: u32 = (\d+);', source)[1])
    value = rtp(chance)
    assert 0 < value < 100
    print(json.dumps({'scope': 'Exact local Train model expectation; not original-game RTP',
                      'wild_per_10000': chance, 'rtp_percent': float(value),
                      'rtp_percent_numerator': str(value.numerator),
                      'rtp_percent_denominator': str(value.denominator)}, indent=2))
