// Exact v0.2.11 evaluator baseline. No production imports or RNG.
pub type Grid = [[u8;5];5];
pub const WILD:u8=0;
pub const LINES: [[usize; 5]; 15] = [
    [0, 0, 0, 0, 0],
    [1, 1, 1, 1, 1],
    [2, 2, 2, 2, 2],
    [3, 3, 3, 3, 3],
    [4, 4, 4, 4, 4],
    [0, 1, 2, 3, 4],
    [4, 3, 2, 1, 0],
    [0, 1, 0, 1, 0],
    [1, 0, 1, 0, 1],
    [1, 2, 1, 2, 1],
    [2, 1, 2, 1, 2],
    [2, 3, 2, 3, 2],
    [3, 2, 3, 2, 3],
    [3, 4, 3, 4, 3],
    [4, 3, 4, 3, 4],
];
pub const PAY: [[u16; 3]; 11] = [
    [0, 0, 200],
    [1, 5, 10],
    [1, 5, 10],
    [1, 5, 10],
    [1, 5, 10],
    [1, 5, 10],
    [5, 25, 50],
    [5, 25, 50],
    [10, 50, 100],
    [10, 50, 100],
    [20, 100, 200],
];
#[derive(Clone,Copy,Default,Debug,PartialEq,Eq)]
pub struct LineWin {
    pub line: u8,
    pub len: u8,
    pub symbol: u8,
    pub value: u64,
    pub multiplier: u16,
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Evaluation {
    pub total: u64,
    pub mask: u32,
    pub lines: [LineWin; 15],
    pub count: usize,
}
pub fn evaluate(grid: &Grid, mults: &[u16; 5], bet: u32, global: u16) -> Evaluation {
    let mut out = Evaluation {
        total: 0,
        mask: 0,
        lines: [LineWin::default(); 15],
        count: 0,
    };
    for (i, line) in LINES.iter().enumerate() {
        let mut best = LineWin::default();
        for target in 0..=10u8 {
            let mut len = 0usize;
            for c in 0..5 {
                let s = grid[line[c]][c];
                if s == target || (target != 0 && s == WILD) {
                    len += 1
                } else {
                    break;
                }
            }
            if len < 3 {
                continue;
            }
            let pay = PAY[target as usize][len - 3] as u64;
            let m = (0..len).map(|c| mults[c]).sum::<u16>().max(1);
            let value = pay * bet as u64 * m as u64 * global.max(1) as u64 / 10;
            if value > best.value {
                best = LineWin {
                    line: i as u8,
                    len: len as u8,
                    symbol: target,
                    value,
                    multiplier: m,
                }
            }
        }
        if best.value > 0 {
            out.total += best.value;
            for c in 0..best.len as usize {
                out.mask |= 1 << (line[c] * 5 + c)
            }
            out.lines[out.count] = best;
            out.count += 1;
        }
    }
    out
}
