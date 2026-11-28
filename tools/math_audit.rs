//! Audit the current public native Game, not an inferred casino math model.
//! Run `cargo run --release --bin math-audit -- --help`. No rendering, custom
//! outcome generator, RNG replacement, feature truncation or wager reset.
use std::{
    env,
    fmt::Write as _,
    fs,
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
        mpsc,
    },
    thread,
    time::Instant,
};
use wanted_round::game::{self, Game, Mode, Phase};
const FUNDS: u64 = 1_000_000_000_000_000;
const MAX_OPERATIONS: u64 = 100_000;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Policy {
    Base,
    Train,
    Duel,
    Dead,
}
impl Policy {
    const ALL: [Self; 4] = [Self::Base, Self::Train, Self::Duel, Self::Dead];
    fn name(self) -> &'static str {
        match self {
            Self::Base => "base",
            Self::Train => "buy_train",
            Self::Duel => "buy_duel",
            Self::Dead => "buy_dead",
        }
    }
    fn mode(self) -> Mode {
        match self {
            Self::Base => Mode::Base,
            Self::Train => Mode::Train,
            Self::Duel => Mode::Duel,
            Self::Dead => Mode::Collect,
        }
    }
    fn price(self) -> u64 {
        if self == Self::Base {
            1
        } else {
            u64::from(self.mode().price())
        }
    }
    fn index(self) -> usize {
        Self::ALL.iter().position(|p| *p == self).unwrap()
    }
}
fn mode_index(mode: Mode) -> usize {
    match mode {
        Mode::Base => 0,
        Mode::Train => 1,
        Mode::Duel => 2,
        Mode::Collect => 3,
        Mode::Showdown => 4,
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Round {
    returned: u64,
    components: [u64; 5],
    feature_entries: [u64; 4],
    grids: [u64; 5],
    duel_actions: u64,
    cues: u64,
    operations: u64,
    cap: bool,
}
fn drain(game: &mut Game) -> u64 {
    let mut n = 0;
    while game.take_cue().is_some() {
        n += 1;
        assert!(n <= 16, "cue queue must remain bounded");
    }
    assert_eq!(
        game.cue_overflows, 0,
        "drain every public operation; never hide overflow"
    );
    n
}
fn observe(round: &mut Round, game: &Game, previous_mode: Mode, previous_phase: Phase) {
    if game.mode != previous_mode && game.mode != Mode::Base {
        round.feature_entries[mode_index(game.mode) - 1] += 1;
    }
    if previous_phase == Phase::Ready && game.phase == Phase::Spin {
        round.grids[mode_index(game.mode)] += 1;
    }
    if previous_phase != Phase::Duel && game.phase == Phase::Duel {
        round.duel_actions += u64::from(game.duels.count);
    }
    if previous_phase != Phase::Award && game.phase == Phase::Award {
        round.components[mode_index(game.mode)] += game.last_win;
    }
}
fn complete(
    game: &mut Game,
    now: &mut u32,
    step: u32,
    mut round: Round,
    before: u64,
    wager: u64,
    history: usize,
) -> Round {
    while game.mode != Mode::Base || game.phase != Phase::Ready {
        round.operations += 1;
        assert!(
            round.operations <= MAX_OPERATIONS,
            "uncompleted paid round (never discard/truncate tails)"
        );
        let old = (game.mode, game.phase);
        match game.phase {
            Phase::Intro | Phase::Summary => assert!(game.activate(*now)),
            _ => {
                *now = now.wrapping_add(step);
                assert!(game.tick(*now) || game.phase == Phase::Award);
            }
        }
        observe(&mut round, game, old.0, old.1);
        round.cues += drain(game);
    }
    let cash = game.credits as i128 - before as i128 + wager as i128;
    assert!(cash >= 0 && cash <= u64::MAX as i128);
    round.returned = cash as u64;
    assert_eq!(
        round.returned, game.round_win,
        "cashflow must equal full settled round_win"
    );
    assert_eq!(
        round.returned,
        round.components.iter().sum::<u64>(),
        "every credited award counted once"
    );
    assert_eq!(
        game.last_win, round.returned,
        "Base WIN preserves complete bonus round"
    );
    assert_eq!(
        game.history_at,
        history.wrapping_add(1),
        "exactly one history record per paid round/buy"
    );
    assert_eq!(game.history[history % 12], round.returned);
    assert!(
        round.returned <= u64::from(game.bet()) * 12500,
        "native12500x cap"
    );
    round.cap = game.max_win;
    round
}
fn run_round(game: &mut Game, policy: Policy, now: &mut u32, step: u32) -> Round {
    assert_eq!((game.mode, game.phase), (Mode::Base, Phase::Ready));
    let before = game.credits;
    let wager = u64::from(game.bet()) * policy.price();
    let history = game.history_at;
    let spins = game.spins;
    let okay = if policy == Policy::Base {
        game.spin(*now)
    } else {
        game.buy(policy.mode(), *now)
    };
    assert!(okay, "funded paid transaction refused");
    assert_eq!(before - game.credits, wager, "exactly one paid debit");
    let mut round = Round::default();
    observe(&mut round, game, Mode::Base, Phase::Ready);
    round.cues += drain(game);
    let round = complete(game, now, step, round, before, wager, history);
    assert_eq!(game.spins - spins, u32::from(policy == Policy::Base));
    round
}
#[derive(Clone, Debug, Default)]
struct Stats {
    n: u64,
    wager: u128,
    returned: u128,
    squares: u128,
    hit: u64,
    zero: u64,
    small: u64,
    even: u64,
    profit: u64,
    cap: u64,
    feature_rounds: u64,
    entries: [u64; 4],
    grids: [u64; 5],
    components: [u128; 5],
    duel_rounds: u64,
    duel_actions: u64,
    cues: u64,
    operations: u64,
    max_operations: u64,
    max_return: u64,
}
impl Stats {
    fn add(&mut self, r: Round, cost: u64) {
        self.n += 1;
        self.wager += u128::from(cost);
        self.returned += u128::from(r.returned);
        self.squares += u128::from(r.returned) * u128::from(r.returned);
        self.hit += u64::from(r.returned > 0);
        self.zero += u64::from(r.returned == 0);
        self.small += u64::from(r.returned > 0 && r.returned < cost);
        self.even += u64::from(r.returned == cost);
        self.profit += u64::from(r.returned > cost);
        self.cap += u64::from(r.cap);
        self.feature_rounds += u64::from(r.feature_entries[..3].iter().any(|&n| n > 0));
        self.duel_rounds += u64::from(r.duel_actions > 0);
        self.duel_actions += r.duel_actions;
        self.cues += r.cues;
        self.operations += r.operations;
        self.max_operations = self.max_operations.max(r.operations);
        self.max_return = self.max_return.max(r.returned);
        for i in 0..4 {
            self.entries[i] += r.feature_entries[i];
        }
        for i in 0..5 {
            self.grids[i] += r.grids[i];
            self.components[i] += u128::from(r.components[i]);
        }
    }
    fn merge(&mut self, b: &Self) {
        self.n += b.n;
        self.wager += b.wager;
        self.returned += b.returned;
        self.squares += b.squares;
        self.hit += b.hit;
        self.zero += b.zero;
        self.small += b.small;
        self.even += b.even;
        self.profit += b.profit;
        self.cap += b.cap;
        self.feature_rounds += b.feature_rounds;
        self.duel_rounds += b.duel_rounds;
        self.duel_actions += b.duel_actions;
        self.cues += b.cues;
        self.operations += b.operations;
        self.max_operations = self.max_operations.max(b.max_operations);
        self.max_return = self.max_return.max(b.max_return);
        for i in 0..4 {
            self.entries[i] += b.entries[i];
        }
        for i in 0..5 {
            self.grids[i] += b.grids[i];
            self.components[i] += b.components[i];
        }
    }
    fn rtp(&self) -> f64 {
        100. * self.returned as f64 / self.wager as f64
    }
    fn variance(&self) -> f64 {
        if self.n < 2 {
            return 0.;
        }
        let n = self.n as f64;
        let cost = self.wager as f64 / n;
        ((self.squares as f64 - (self.returned as f64).powi(2) / n) / (n - 1.) / (cost * cost))
            .max(0.)
    }
    fn json(&self) -> String {
        assert_eq!(self.zero + self.small + self.even + self.profit, self.n);
        assert_eq!(self.hit + self.zero, self.n);
        assert_eq!(self.returned, self.components.iter().sum::<u128>());
        let mut out = String::new();
        write!(out,"{{\"paid_rounds\":{},\"wager_cents\":{},\"returned_cents\":{},\"net_cents\":{},\"return_sum_squares_cents2\":\"{}\",\"rtp_percent\":{:.10},\"return_multiple_sample_variance\":{:.10},\"hit_rounds\":{},\"zero_payout_rounds\":{},\"small_payout_below_paid_cost_rounds\":{},\"break_even_rounds\":{},\"net_winning_rounds\":{},\"net_losing_rounds\":{},\"feature_entry_rounds\":{},\"capped_rounds\":{},\"vs_trigger_rounds\":{},\"vs_actions\":{},\"maximum_return_cents\":{},\"max_public_operations_per_round\":{},\"public_operations\":{},\"drained_cues\":{},\"cue_overflows\":0,\"feature_entries_train_duel_dead_showdown\":{:?},\"grid_spins_base_train_duel_collect_showdown\":{:?},\"returned_cents_base_train_duel_collect_showdown\":{:?},\"frequencies_percent\":{{\"hit\":{:.10},\"zero_payout\":{:.10},\"small_payout_below_paid_cost\":{:.10},\"net_losing\":{:.10},\"feature_entry\":{:.10},\"cap\":{:.10}}}}}",self.n,self.wager,self.returned,self.returned as i128-self.wager as i128,self.squares,self.rtp(),self.variance(),self.hit,self.zero,self.small,self.even,self.profit,self.zero+self.small,self.feature_rounds,self.cap,self.duel_rounds,self.duel_actions,self.max_return,self.max_operations,self.operations,self.cues,self.entries,self.grids,self.components,100.*self.hit as f64/self.n as f64,100.*self.zero as f64/self.n as f64,100.*self.small as f64/self.n as f64,100.*(self.zero+self.small)as f64/self.n as f64,100.*self.feature_rounds as f64/self.n as f64,100.*self.cap as f64/self.n as f64).unwrap();
        out
    }
}
#[derive(Clone)]
struct Config {
    batches: usize,
    base: u64,
    buy: u64,
    seed: u64,
    step: u32,
    threads: usize,
    bet: u32,
    policies: Vec<Policy>,
    output: Option<PathBuf>,
}
#[derive(Clone, Copy)]
struct Job {
    policy: Policy,
    batch: usize,
    seed: u64,
    rounds: u64,
}
struct Batch {
    job: Job,
    stats: Stats,
    final_rng: u64,
}
impl Batch {
    fn json(&self) -> String {
        format!(
            "{{\"policy\":\"{}\",\"batch\":{},\"seed\":\"0x{:016x}\",\"final_outcome_rng\":\"0x{:016x}\",\"stats\":{}}}",
            self.job.policy.name(),
            self.job.batch,
            self.job.seed,
            self.final_rng,
            self.stats.json()
        )
    }
}
fn splitmix64(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9e3779b97f4a7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
    z ^ (z >> 31)
}
fn simulate(job: Job, cfg: &Config) -> Batch {
    let mut game = Game::new(job.seed);
    game.credits = FUNDS;
    game.bet_index = game::BETS.iter().position(|&b| b == cfg.bet).unwrap();
    let mut stats = Stats::default();
    let mut now = 0;
    let cost = u64::from(cfg.bet) * job.policy.price();
    for _ in 0..job.rounds {
        stats.add(run_round(&mut game, job.policy, &mut now, cfg.step), cost);
    }
    Batch {
        job,
        stats,
        final_rng: game.rng,
    }
}
fn student_t(df: usize) -> f64 {
    const T: [f64; 30] = [
        12.706204736,
        4.30265273,
        3.182446305,
        2.776445105,
        2.570581836,
        2.446911851,
        2.364624252,
        2.306004135,
        2.262157163,
        2.228138852,
        2.20098516,
        2.17881283,
        2.160368656,
        2.144786688,
        2.131449546,
        2.119905299,
        2.109815578,
        2.10092204,
        2.093024054,
        2.085963447,
        2.079613845,
        2.073873068,
        2.06865761,
        2.063898562,
        2.059538553,
        2.055529439,
        2.051830516,
        2.048407142,
        2.045229642,
        2.042272456,
    ];
    assert!(df > 0);
    if df <= 30 {
        return T[df - 1];
    }
    let z: f64 = 1.959963984540054;
    let n = df as f64;
    z + (z.powi(3) + z) / (4. * n) + (5. * z.powi(5) + 16. * z.powi(3) + 3. * z) / (96. * n * n)
}
fn ci(values: &[f64]) -> String {
    let n = values.len();
    if n < 2 {
        return "null".into();
    }
    let mean = values.iter().sum::<f64>() / n as f64;
    let variance = values.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (n - 1) as f64;
    let se = (variance / n as f64).sqrt();
    let t = student_t(n - 1);
    format!(
        "{{\"method\":\"Student-t over independently seeded equal-size batch RTP means\",\"batches\":{n},\"df\":{},\"t_critical\":{t:.10},\"mean_percent\":{mean:.10},\"standard_error_percentage_points\":{se:.10},\"low_percent\":{:.10},\"high_percent\":{:.10}}}",
        n - 1,
        mean - t * se,
        mean + t * se
    )
}
fn source_json() -> String {
    let entries = [
        ("math_model.rs", include_bytes!("../src/math_model.rs").as_slice()),
        ("outcome_random.rs", include_bytes!("../src/outcome_random.rs").as_slice()),
        ("game.rs", include_bytes!("../src/game.rs").as_slice()),
        ("duel.rs", include_bytes!("../src/duel.rs").as_slice()),
        (
            "reel_motion.rs",
            include_bytes!("../src/reel_motion.rs").as_slice(),
        ),
        ("math_audit.rs", include_bytes!("math_audit.rs").as_slice()),
    ];
    format!(
        "{{{}}}",
        entries
            .iter()
            .map(|(name, source)| format!("\"{name}\":\"{}\"", sha256(source)))
            .collect::<Vec<_>>()
            .join(",")
    )
}
fn report(cfg: &Config, batches: &[Batch], elapsed: f64) -> String {
    let mut policies = Vec::new();
    for &policy in &cfg.policies {
        let selected: Vec<_> = batches.iter().filter(|b| b.job.policy == policy).collect();
        let mut total = Stats::default();
        for b in &selected {
            total.merge(&b.stats)
        }
        let means: Vec<_> = selected.iter().map(|b| b.stats.rtp()).collect();
        policies.push(format!("{{\"policy\":\"{}\",\"paid_cost_in_base_stakes\":{},\"aggregate\":{},\"rtp_95_percent_batch_ci\":{},\"batches\":[{}]}}",policy.name(),policy.price(),total.json(),ci(&means),selected.iter().map(|b|b.json()).collect::<Vec<_>>().join(",")));
    }
    format!(
        "{{\"schema\":\"wanted-native-math-audit-v1\",\"scope\":\"Current offline native Game policy; simulator parameters are not the original proprietary model and are not calibrated by this audit. No casino-RTP identity claim.\",\"package_version\":\"{}\",\"compiled_source_sha256\":{},\"configuration\":{{\"master_seed\":\"0x{:016x}\",\"batches_per_policy\":{},\"base_rounds_per_batch\":{},\"buy_rounds_per_batch\":{},\"base_stake_cents\":{},\"tick_step_ms\":{},\"threads\":{},\"initial_funds_cents_per_batch\":{},\"max_public_operations_per_round\":{},\"round_end\":\"Base/Ready after all Intro/Summary activations and triggered features\",\"rng\":\"unchanged rejection-sampled Game::random xorshift64*\",\"paid_denominator\":\"one Base stake or one80/200/400-stake buy, never free spins\",\"cap_base_stakes\":12500,\"art_waits\":false}},\"wall_seconds\":{elapsed:.6},\"policies\":[{}]}}\n",
        env!("CARGO_PKG_VERSION"),
        source_json(),
        cfg.seed,
        cfg.batches,
        cfg.base,
        cfg.buy,
        cfg.bet,
        cfg.step,
        cfg.threads,
        FUNDS,
        MAX_OPERATIONS,
        policies.join(",")
    )
}
fn number(value: &str) -> Result<u64, String> {
    if let Some(s) = value.strip_prefix("0x") {
        u64::from_str_radix(s, 16)
    } else {
        value.parse()
    }
    .map_err(|_| format!("invalid number {value}"))
}
fn config() -> Result<Option<Config>, String> {
    let mut c = Config {
        batches: 20,
        base: 1_000_000,
        buy: 50_000,
        seed: 0x57414e5445442026,
        step: 100_000,
        threads: 4,
        bet: Game::new(1).bet(),
        policies: Policy::ALL.to_vec(),
        output: None,
    };
    let mut args = env::args().skip(1);
    while let Some(k) = args.next() {
        if k == "--help" {
            println!(
                "math-audit [--batches20] [--base-rounds-per-batch1000000] [--buy-rounds-per-batch50000] [--seed0x57414e5445442026] [--step-ms100000] [--threads4] [--bet-cents200] [--policy all|base|buy_train|buy_duel|buy_dead] [--output PATH]\nSeparate each flag and value with a space. Defaults:20M complete paid Base rounds +1M of each buy. All outcomes use unchanged public native Game calls. Source hashes describe COMPILED code. No source art, server math or original RTP calibration is inferred."
            );
            return Ok(None);
        }
        let v = args
            .next()
            .ok_or_else(|| format!("missing value for {k}"))?;
        match k.as_str() {
            "--batches" => c.batches = number(&v)?.try_into().map_err(|_| "batch size")?,
            "--base-rounds-per-batch" => c.base = number(&v)?,
            "--buy-rounds-per-batch" => c.buy = number(&v)?,
            "--seed" => c.seed = number(&v)?,
            "--step-ms" => c.step = number(&v)?.try_into().map_err(|_| "step size")?,
            "--threads" => c.threads = number(&v)?.try_into().map_err(|_| "thread count")?,
            "--bet-cents" => c.bet = number(&v)?.try_into().map_err(|_| "bet size")?,
            "--policy" => {
                c.policies = if v == "all" {
                    Policy::ALL.to_vec()
                } else {
                    vec![
                        *Policy::ALL
                            .iter()
                            .find(|p| p.name() == v)
                            .ok_or_else(|| format!("unknown policy {v}"))?,
                    ]
                }
            }
            "--output" => c.output = Some(v.into()),
            _ => return Err(format!("unknown argument {k}")),
        }
    }
    if c.batches == 0
        || c.batches > 1000
        || c.base == 0
        || c.buy == 0
        || c.threads == 0
        || c.threads > 32
        || c.step == 0
        || c.step > 1_000_000
        || !game::BETS.contains(&c.bet)
    {
        return Err("positive counts,1..1000 batches,1..32 threads,1..1000000ms step and a supported stake required".into());
    }
    Ok(Some(c))
}
fn main() {
    if let Err(e) = execute() {
        eprintln!("math-audit ERROR: {e}");
        std::process::exit(1)
    }
}
fn execute() -> Result<(), String> {
    let Some(cfg) = config()? else { return Ok(()) };
    let start = Instant::now();
    let mut jobs = Vec::new();
    for &policy in &cfg.policies {
        for batch in 0..cfg.batches {
            jobs.push(Job {
                policy,
                batch,
                seed: splitmix64(
                    cfg.seed
                        ^ (policy.index() as u64 + 1).wrapping_mul(0xd1b54a32d192ed03)
                        ^ batch as u64,
                )
                .max(1),
                rounds: if policy == Policy::Base {
                    cfg.base
                } else {
                    cfg.buy
                },
            })
        }
    }
    let expected = jobs.len();
    let jobs = Arc::new(jobs);
    let next = Arc::new(AtomicUsize::new(0));
    let mut batches = Vec::new();
    let batch_dir = cfg.output.as_ref().map(|p| p.with_extension("batches"));
    if let Some(p) = &batch_dir {
        fs::create_dir_all(p).map_err(|e| e.to_string())?;
    }
    thread::scope(|scope| {
        let (tx, rx) = mpsc::channel();
        for _ in 0..cfg.threads.min(expected) {
            let (jobs, next, tx, cfg) = (Arc::clone(&jobs), Arc::clone(&next), tx.clone(), &cfg);
            scope.spawn(move || {
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    let Some(&job) = jobs.get(i) else { break };
                    tx.send(simulate(job, cfg)).unwrap();
                }
            });
        }
        drop(tx);
        for b in rx {
            eprintln!(
                "completed {} batch={} rounds={} RTP={:.6}% max_operations={} elapsed={:.3}s",
                b.job.policy.name(),
                b.job.batch,
                b.stats.n,
                b.stats.rtp(),
                b.stats.max_operations,
                start.elapsed().as_secs_f64()
            );
            if let Some(dir) = &batch_dir {
                fs::write(
                    dir.join(format!("{}-{:03}.json", b.job.policy.name(), b.job.batch)),
                    b.json(),
                )
                .expect("write audit batch checkpoint");
            }
            batches.push(b);
        }
    });
    assert_eq!(batches.len(), expected);
    batches.sort_by_key(|b| (b.job.policy.index(), b.job.batch));
    let json = report(&cfg, &batches, start.elapsed().as_secs_f64());
    if let Some(path) = &cfg.output {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let temp = path.with_extension("tmp");
        fs::write(&temp, &json).map_err(|e| e.to_string())?;
        fs::rename(temp, path).map_err(|e| e.to_string())?;
    } else {
        print!("{json}");
    }
    Ok(())
}

// Small standard SHA256 avoids dependencies and hashes compile-time source
// bytes, not whatever a concurrently edited runtime checkout contains.
fn sha256(input: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h = [
        0x6a09e667u32,
        0xbb67ae85,
        0x3c6ef372,
        0xa54ff53a,
        0x510e527f,
        0x9b05688c,
        0x1f83d9ab,
        0x5be0cd19,
    ];
    let mut data = input.to_vec();
    data.push(0x80);
    while data.len() % 64 != 56 {
        data.push(0)
    }
    data.extend_from_slice(&(input.len() as u64 * 8).to_be_bytes());
    for block in data.chunks_exact(64) {
        let mut w = [0u32; 64];
        for (i, b) in block.chunks_exact(4).enumerate() {
            w[i] = u32::from_be_bytes(b.try_into().unwrap())
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let [a, b, c, d, e, f, g, j] = h;
        let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut j) = (a, b, c, d, e, f, g, j);
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let t1 = j
                .wrapping_add(s1)
                .wrapping_add((e & f) ^ (!e & g))
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let t2 = s0.wrapping_add((a & b) ^ (a & c) ^ (b & c));
            j = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (i, v) in [a, b, c, d, e, f, g, j].into_iter().enumerate() {
            h[i] = h[i].wrapping_add(v);
        }
    }
    h.iter().map(|v| format!("{v:08x}")).collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn source_sha256_has_independent_standard_vectors() {
        assert_eq!(
            sha256(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            sha256(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            sha256(&vec![b'a'; 1_000_000]),
            "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0"
        );
    }
    #[test]
    fn timing_granularity_changes_no_paid_round_outcomes_or_rng() {
        for policy in Policy::ALL {
            let mut a = Game::new(0xabc777);
            a.credits = FUNDS;
            let mut b = a.clone();
            let (mut at, mut bt) = (0, 0);
            for _ in 0..2000 {
                let ar = run_round(&mut a, policy, &mut at, 1000);
                let br = run_round(&mut b, policy, &mut bt, 100000);
                assert_eq!(
                    (
                        ar.returned,
                        ar.components,
                        ar.feature_entries,
                        ar.grids,
                        ar.duel_actions,
                        ar.cap
                    ),
                    (
                        br.returned,
                        br.components,
                        br.feature_entries,
                        br.grids,
                        br.duel_actions,
                        br.cap
                    )
                );
                assert_eq!(
                    (a.rng, a.visual_rng, a.credits, a.grid, a.history),
                    (b.rng, b.visual_rng, b.credits, b.grid, b.history)
                );
            }
        }
    }
    #[test]
    fn manual_zero_and_known_small_win_use_single_paid_debit() {
        for win in [false, true] {
            let mut g = Game::new(3);
            g.credits = FUNDS;
            let before = g.credits;
            let bet = u64::from(g.bet());
            assert!(g.spin(0));
            g.grid = [[game::BLANK; 5]; 5];
            if win {
                g.grid[0][..3].fill(1)
            }
            let r = Round {
                grids: [1, 0, 0, 0, 0],
                cues: drain(&mut g),
                ..Default::default()
            };
            let mut now = 0;
            let result = complete(&mut g, &mut now, 100000, r, before, bet, 0);
            assert_eq!(result.returned, if win { bet / 10 } else { 0 });
        }
    }
    #[test]
    fn bonus_buys_charge_once_include_all_free_and_showdown_spins() {
        for policy in [Policy::Train, Policy::Duel, Policy::Dead] {
            let mut g = Game::new(37);
            g.credits = FUNDS;
            let before = g.credits;
            let cost = u64::from(g.bet()) * policy.price();
            let r = run_round(&mut g, policy, &mut 0, 100000);
            assert_eq!(
                g.credits as i128,
                before as i128 - cost as i128 + r.returned as i128
            );
            assert_eq!(r.grids[0], 0);
            assert_eq!(r.feature_entries[policy.index() - 1], 1);
            if policy == Policy::Dead {
                assert_eq!(r.feature_entries[3], 1);
                assert_eq!(r.grids[4], 3)
            } else {
                assert!(r.grids[policy.index()] <= 10)
            }
        }
    }
    #[test]
    fn real_triggered_feature_stays_inside_the_one_base_paid_round() {
        let mut g = Game::new(9);
        g.credits = FUNDS;
        let before = g.credits;
        let cost = u64::from(g.bet());
        assert!(g.spin(0));
        g.grid = [[game::BLANK; 5]; 5];
        g.grid[0][..3].fill(game::TRAIN);
        let r = Round {
            grids: [1, 0, 0, 0, 0],
            cues: drain(&mut g),
            ..Default::default()
        };
        let r = complete(&mut g, &mut 0, 100000, r, before, cost, 0);
        assert_eq!(r.feature_entries[0], 1);
        assert_eq!(r.grids[0], 1);
        assert!(r.grids[1] > 0);
    }
    #[test]
    fn manual_partial_remaining_cap_is_credited_and_recorded_exactly() {
        let mut g = Game::new(1);
        g.credits = FUNDS;
        let bet = u64::from(g.bet());
        assert!(g.spin(0));
        drain(&mut g);
        let cap = bet * 12500;
        g.round_win = cap - 10;
        g.credits += cap - 10;
        g.grid = [[10; 5]; 5];
        assert!(g.tick(100000));
        drain(&mut g);
        assert_eq!(g.last_win, 10);
        assert_eq!(g.round_win, cap);
        assert!(g.max_win);
        assert_eq!(g.remaining, 0);
        assert_eq!(g.pending, Mode::Base);
        assert!(g.activate(100000));
        drain(&mut g);
        assert_eq!(g.history[0], cap);
        assert_eq!(g.credits, FUNDS - bet + cap);
    }
    #[test]
    fn statistics_denominators_classification_and_batch_ci_are_checked() {
        let mut s = Stats::default();
        for amount in [0, 50, 100, 250] {
            s.add(
                Round {
                    returned: amount,
                    components: [amount, 0, 0, 0, 0],
                    ..Default::default()
                },
                100,
            )
        }
        assert_eq!(
            (
                s.wager, s.returned, s.hit, s.zero, s.small, s.even, s.profit
            ),
            (400, 400, 3, 1, 1, 1, 1)
        );
        assert_eq!(s.rtp(), 100.);
        assert!((s.variance() - 7. / 6.).abs() < 1e-12);
        assert_eq!(ci(&[100.]), "null");
        assert!(ci(&[90., 110.]).contains("mean_percent\":100.0000000000"));
        assert!((student_t(19) - 2.093024054).abs() < 1e-10);
    }
}
