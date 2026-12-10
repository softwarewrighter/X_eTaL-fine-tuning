//! The model: the demo's training program (dynamic-training.xtl) run
//! live (4 layers, 5 steps), and its replay program (replay.xtl) run
//! on the records the offline trainer wrote (data/dynamic-L.txt,
//! data/gates-L.txt, and from lesson D4's start data/d4start-L.txt,
//! data/d4gates-L.txt) and lesson D4's (data/baseline-L.txt,
//! data/hc-L.txt, data/mhc-L.txt) for a depth; their printed lines,
//! their charts and the Check report read back. Nothing here trains,
//! sums or checks anything: every number is X_eTaL's, the live run's
//! or the offline runs'.

use microscope::run::{numbers, output_pictures, output_with};

/// The training program and the replay program.
pub const PROGRAM: &str = include_str!("../../dynamic-training.xtl");
pub const REPLAY: &str = include_str!("../../replay.xtl");

/// The live run: its depth and steps (the program's own), the
/// gradient entries it checks, and the lines it prints (its chart
/// aside): the record, the gating factors as trained, the numbers
/// trained, the gradient two ways, three checks and the summary.
pub const LIVE_L: usize = 4;
pub const LIVE_STEPS: usize = 5;
pub const CHECKED: usize = 6;
pub const CHECKS: usize = 3;
pub const PRINTED: usize = 5 + CHECKS + 1;

/// What a record holds per step, and the offline runs' steps.
pub const FIELDS: usize = 6;
pub const STEPS: usize = 800;
pub const DEPTHS: [usize; 3] = [12, 24, 48];
/// The lines the replay prints (its three charts aside), and the
/// figures it gives for each run.
pub const REPLAY_PRINTED: usize = 6;
pub const FIGURES: usize = 7;
/// The runs the replay sets side by side, in its order.
pub const RUNS_SHOWN: [&str; 5] = ["the plain skip", "HC", "mHC, static tables", "mHC, dynamic tables, the paper's start", "mHC, dynamic tables, lesson D4's start"];

/// The entries the gradient check looks at, in the program's order.
pub const ENTRIES: [&str; CHECKED] = [
    "layer 1, the block's first table",
    "layer 1, the gating factor of H_pre",
    "layer 1, a number of phi",
    "layer 2, the gating factor of H_res",
    "layer 2, a bias of H_res",
    "the unembedding",
];

/// The data files, as the replay reads them.
pub const FILES: [(&str, &str); 23] = [
    ("data/baseline-12.txt", include_str!("../../data/baseline-12.txt")),
    ("data/baseline-24.txt", include_str!("../../data/baseline-24.txt")),
    ("data/baseline-48.txt", include_str!("../../data/baseline-48.txt")),
    ("data/hc-12.txt", include_str!("../../data/hc-12.txt")),
    ("data/hc-24.txt", include_str!("../../data/hc-24.txt")),
    ("data/hc-48.txt", include_str!("../../data/hc-48.txt")),
    ("data/mhc-12.txt", include_str!("../../data/mhc-12.txt")),
    ("data/mhc-24.txt", include_str!("../../data/mhc-24.txt")),
    ("data/mhc-48.txt", include_str!("../../data/mhc-48.txt")),
    ("data/dynamic-4.txt", include_str!("../../data/dynamic-4.txt")),
    ("data/dynamic-12.txt", include_str!("../../data/dynamic-12.txt")),
    ("data/dynamic-24.txt", include_str!("../../data/dynamic-24.txt")),
    ("data/dynamic-48.txt", include_str!("../../data/dynamic-48.txt")),
    ("data/gates-4.txt", include_str!("../../data/gates-4.txt")),
    ("data/gates-12.txt", include_str!("../../data/gates-12.txt")),
    ("data/gates-24.txt", include_str!("../../data/gates-24.txt")),
    ("data/gates-48.txt", include_str!("../../data/gates-48.txt")),
    ("data/d4start-12.txt", include_str!("../../data/d4start-12.txt")),
    ("data/d4start-24.txt", include_str!("../../data/d4start-24.txt")),
    ("data/d4start-48.txt", include_str!("../../data/d4start-48.txt")),
    ("data/d4gates-12.txt", include_str!("../../data/d4gates-12.txt")),
    ("data/d4gates-24.txt", include_str!("../../data/d4gates-24.txt")),
    ("data/d4gates-48.txt", include_str!("../../data/d4gates-48.txt")),
];
/// What made the records: this demo's trainer, and lesson D4's.
pub const RUNS: &str = include_str!("../../data/runs.txt");
pub const STATIC_RUNS: &str = include_str!("../../data/static-runs.txt");

/// The replay program at depth `d`: one line changes.
pub fn replay_with(d: usize) -> String {
    REPLAY.replacen("depth := \"48\"\n", &format!("depth := \"{d}\"\n"), 1)
}

/// One check of the Check library's report.
#[derive(Clone, Debug, PartialEq)]
pub struct Check {
    pub name: String,
    pub ok: bool,
    pub line: String,
}

/// A report line, `ok: name` or `FAIL: name: expected ..., got ...`.
pub fn check(line: &str) -> Result<Check, String> {
    if let Some(name) = line.strip_prefix("ok: ") {
        Ok(Check { name: name.to_string(), ok: true, line: line.to_string() })
    } else if let Some(rest) = line.strip_prefix("FAIL: ") {
        let name = rest.split(": expected").next().unwrap_or(rest);
        Ok(Check { name: name.to_string(), ok: false, line: line.to_string() })
    } else {
        Err(format!("not a check: {line}"))
    }
}

/// A record, a row a step: loss, gradient size, forward gain, backward
/// gain, proxy, NaN or infinite.
#[derive(Clone, Debug, PartialEq)]
pub struct Record(pub Vec<f64>);

impl Record {
    /// Field `k` (0 loss, 1 gradient size, 2 forward gain, 3 backward
    /// gain, 4 proxy, 5 NaN) at step `t` (from 1).
    pub fn at(&self, t: usize, k: usize) -> f64 {
        self.0[(t - 1) * FIELDS + k]
    }
    pub fn steps(&self) -> usize {
        self.0.len() / FIELDS
    }
}

/// The live run.
#[derive(Clone, Debug, PartialEq)]
pub struct Run {
    pub record: Record,
    /// The gating factors after the run, a layer a row: H_pre's,
    /// H_post's, H_res's.
    pub gates: Vec<f64>,
    /// The numbers trained: per layer, in the embeddings, in all.
    pub counts: Vec<f64>,
    pub written: Vec<f64>,
    pub central: Vec<f64>,
    pub chart: String,
    pub checks: Vec<Check>,
    pub summary: String,
}

/// Run the training program live.
pub fn run() -> Result<Run, String> {
    let (out, pictures) = output_pictures(PROGRAM, PRINTED)?;
    let chart = pictures.into_iter().next().ok_or("the program drew no chart")?;
    Ok(Run {
        record: Record(numbers(&out[0], LIVE_STEPS * FIELDS)?),
        gates: numbers(&out[1], LIVE_L * 3)?,
        counts: numbers(&out[2], 3)?,
        written: numbers(&out[3], CHECKED)?,
        central: numbers(&out[4], CHECKED)?,
        chart,
        checks: (5..5 + CHECKS).map(|k| check(&out[k])).collect::<Result<Vec<_>, _>>()?,
        summary: out[5 + CHECKS].clone(),
    })
}

/// The replay at one depth.
#[derive(Clone, Debug, PartialEq)]
pub struct Replay {
    pub depth: usize,
    /// The loss, the gradient size, the gating factors: one chart each.
    pub charts: Vec<String>,
    /// Seven figures for each of the five runs (RUNS_SHOWN).
    pub figures: Vec<f64>,
    /// The gating factors as trained from the paper's start, a layer a
    /// row; the largest and the smallest of each kind (H_pre, H_post,
    /// H_res), from the paper's start and from lesson D4's.
    pub gates: Vec<f64>,
    pub largest: Vec<f64>,
    pub smallest: Vec<f64>,
    pub d4_largest: Vec<f64>,
    pub d4_smallest: Vec<f64>,
}

impl Replay {
    /// Figure `k` of run `s`: 0 the first loss, 1 the last, 2 the
    /// smallest, 3 the last gradient size, 4 the last forward gain, 5
    /// the largest gradient size, 6 the NaN steps.
    pub fn fig(&self, s: usize, k: usize) -> f64 {
        self.figures[s * FIGURES + k]
    }
}

/// The records, as the files the replay reads.
pub fn files() -> Vec<(String, String)> {
    FILES.iter().map(|(n, t)| (n.to_string(), t.to_string())).collect()
}

/// Replay the offline runs at depth `d`.
pub fn replay(d: usize) -> Result<Replay, String> {
    let (out, charts) = output_with(&files(), &replay_with(d), REPLAY_PRINTED)?;
    if charts.len() != 3 {
        return Err(format!("the replay drew {} charts, not 3", charts.len()));
    }
    Ok(Replay {
        depth: d,
        charts,
        figures: numbers(&out[0], 5 * FIGURES)?,
        gates: numbers(&out[1], d * 3)?,
        largest: numbers(&out[2], 3)?,
        smallest: numbers(&out[3], 3)?,
        d4_largest: numbers(&out[4], 3)?,
        d4_smallest: numbers(&out[5], 3)?,
    })
}

/// The recorded dynamic run at `depth` (4, 12, 24 or 48), as the
/// trainer wrote it.
pub fn recorded(depth: usize) -> Result<Record, String> {
    let name = format!("data/dynamic-{depth}.txt");
    let text = FILES.iter().find(|(n, _)| *n == name).ok_or("no such depth")?.1;
    Ok(Record(numbers(text.trim(), STEPS * FIELDS)?))
}
