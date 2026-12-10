//! The page, experiment D5b of the depth track, for new eyes: does a
//! deep stack still learn when the mixing tables depend on the input?
//! The question, the background, the rationale and the purpose; part
//! 1, a short run computed in the browser, with its gradient check;
//! part 2, the offline runs replayed beside lesson D4's at the depth
//! picked; part 3, the gating factors as trained; the summary and what
//! is next; the code (Advanced). Presentation only: every number is
//! one X_eTaL printed, live or in the records, and Rust never trains,
//! sums or checks anything.

use yew::prelude::*;

use lesson::arithmetic::{rounded, show};
use lesson::chrome::{footer, frame, header, Frame};
use lesson::code::Linker;
use lesson::eli5::{index, li, p, prose, Here};
use lesson::explain::{table, words};
use lesson::link::param;
use lesson::mode::{when, Mode, Switch};
use microscope::chrome::picture;
use microscope::run::now;

use crate::micro::{recorded, replay, replay_with, run, Replay, Run, DEPTHS, ENTRIES, LIVE_L, LIVE_STEPS, PROGRAM, REPLAY, RUNS, RUNS_SHOWN, STATIC_RUNS, STEPS};
use crate::text;

/// A numbered part of the lesson.
fn part(n: usize, title: &str, body: Html) -> Html {
    html! {
        <section class="panel part">
            <h2><span class="n">{ n }</span>{ title.to_string() }</h2>
            { body }
        </section>
    }
}

/// A number as the prose quotes it: six decimals, or in powers of ten
/// when very large or very small.
fn cut(v: f64) -> String {
    let a = v.abs();
    if v == 0.0 {
        "0".into()
    } else if a >= 1e6 || a < 1e-4 {
        format!("{v:.2e}")
    } else {
        show(rounded(v, 6))
    }
}

/// A sentence with its `{marks}` filled, then drawn as prose.
fn said(text: &str, fills: &[(&str, String)]) -> Html {
    let mut s = text.to_string();
    for (mark, value) in fills {
        s = s.replace(&format!("{{{mark}}}"), value);
    }
    prose(&s)
}

/// A row of buttons, one per choice.
fn buttons(names: &[(String, String)], chosen: usize, on: Callback<usize>) -> Html {
    let items = names.iter().enumerate().map(|(i, (title, setup))| {
        let onclick = { let on = on.clone(); Callback::from(move |_| on.emit(i)) };
        html! { <button type="button" class={classes!("preset", (i == chosen).then_some("on"))} {onclick} aria-pressed={(i == chosen).to_string()}><b>{ title.clone() }</b><span>{ setup.clone() }</span></button> }
    });
    html! { <div class="presets">{ for items }</div> }
}

/// Part 1: the run in your browser.
fn live(r: &Run) -> Html {
    let rec = &r.record;
    let full = recorded(LIVE_L).ok();
    let fills = [
        ("steps", LIVE_STEPS.to_string()),
        ("layers", LIVE_L.to_string()),
        ("loss1", cut(rec.at(1, 0))),
        ("lossN", cut(rec.at(LIVE_STEPS, 0))),
        ("liveN", cut(rec.at(LIVE_STEPS, 0))),
        ("grad1", cut(rec.at(1, 1))),
        ("gradN", cut(rec.at(LIVE_STEPS, 1))),
        ("gainN", cut(rec.at(LIVE_STEPS, 2))),
        ("recN", full.as_ref().map_or("?".into(), |f| cut(f.at(LIVE_STEPS, 0)))),
        ("rec800", full.as_ref().map_or("?".into(), |f| cut(f.at(STEPS, 0)))),
        ("summary", r.summary.clone()),
        ("per", show(r.counts[0])),
        ("emb", show(r.counts[1])),
        ("total", show(r.counts[2])),
    ];
    let rows = ENTRIES.iter().enumerate().map(|(i, e)| html! {
        <tr><th scope="row">{ e.to_string() }</th><td>{ format!("{:.9}", r.written[i]) }</td><td>{ format!("{:.9}", r.central[i]) }</td></tr>
    });
    let lines = r.checks.iter().map(|c| html! { <li class={classes!("check", if c.ok { "ok" } else { "fail" })}><code>{ c.line.clone() }</code></li> });
    html! { <>
        <p>{ said(text::LIVE[0], &fills) }</p>
        { picture(&r.chart, "The loss and the gradient size at each step of the run computed in your browser, in powers of ten") }
        <div class="said" role="status"><p>{ said(text::LIVE[1], &fills) }</p></div>
        <h3>{"The gradient, checked"}</h3>
        <p>{ said(text::LIVE[2], &fills) }</p>
        <div class="scroll">
            <table class="vectors">
                <caption>{"The gradient by six weights, two ways, from this run (nine decimals)"}</caption>
                <thead><tr><th></th><th scope="col">{"through the library"}</th><th scope="col">{"central differences"}</th></tr></thead>
                <tbody>{ for rows }</tbody>
            </table>
        </div>
        <ul class="checks">{ for lines }</ul>
        <p>{ said(text::LIVE[3], &fills) }</p>
    </> }
}

/// Part 2: the recorded runs, beside lesson D4's.
fn recorded_runs(rp: &Replay, depth: usize, on: Callback<usize>) -> Html {
    let fills = [
        ("b", cut(rp.fig(0, 1))),
        ("h", cut(rp.fig(1, 1))),
        ("m", cut(rp.fig(2, 1))),
        ("d", cut(rp.fig(3, 1))),
        ("e", cut(rp.fig(4, 1))),
        ("egain", cut(rp.fig(4, 4))),
        ("dbig", cut(rp.fig(3, 5))),
        ("ebig", cut(rp.fig(4, 5))),
        ("mbig", cut(rp.fig(2, 5))),
        ("dmin", cut(rp.fig(3, 2))),
        ("dg", cut(rp.fig(3, 3))),
        ("dgain", cut(rp.fig(3, 4))),
        ("mgain", cut(rp.fig(2, 4))),
        ("hgain", cut(rp.fig(1, 4))),
        ("nans", (0..5).map(|s| show(rp.fig(s, 6))).collect::<Vec<_>>().join(", ")),
    ];
    let names: Vec<(String, String)> = DEPTHS.iter().map(|d| (format!("{d} layers"), format!("the five runs at {d} layers, 800 steps each"))).collect();
    let titles = ["The loss, each step", "The gradient size, each step"];
    let charts = rp.charts.iter().take(2).zip(titles).map(|(c, t)| html! { <div class="chart">{ picture(c, &format!("{t}, the five recorded runs at {} layers (measured, offline, replayed)", rp.depth)) }</div> });
    let row = |s: usize| html! {
        <tr><th scope="row">{ RUNS_SHOWN[s] }</th><td>{ cut(rp.fig(s, 0)) }</td><td>{ cut(rp.fig(s, 1)) }</td><td>{ cut(rp.fig(s, 2)) }</td><td>{ cut(rp.fig(s, 3)) }</td><td>{ cut(rp.fig(s, 5)) }</td><td>{ cut(rp.fig(s, 4)) }</td><td>{ show(rp.fig(s, 6)) }</td></tr>
    };
    // Whether the dynamic run from the paper's start learned at this depth: its last loss under 0.01, the page's meaning of learned.
    let stuck = rp.fig(3, 1) >= 0.01;
    html! { <>
        { buttons(&names, DEPTHS.iter().position(|d| *d == depth).unwrap_or(2), on) }
        { p(text::RECORDED[0]) }
        <div class="charts">{ for charts }</div>
        <div class="scroll">
            <table class="vectors depths">
                <caption>{ format!("The five recorded runs at {} layers, measured (offline, replayed)", rp.depth) }</caption>
                <thead><tr><th></th><th scope="col">{"loss, step 1"}</th><th scope="col">{"loss, step 800"}</th><th scope="col">{"smallest loss"}</th><th scope="col">{"gradient size, step 800"}</th><th scope="col">{"largest gradient size"}</th><th scope="col">{"forward gain, step 800"}</th><th scope="col">{"NaN events"}</th></tr></thead>
                <tbody>{ for (0..5).map(row) }</tbody>
            </table>
        </div>
        <div class="said" role="status">
            <p>{ said(text::RECORDED[1], &fills) }</p>
            <p>{ said(if stuck { text::RECORDED[3] } else { text::RECORDED[2] }, &fills) }</p>
            <p>{ said(text::RECORDED[4], &fills) }</p>
            <p>{ said(text::RECORDED[5], &fills) }</p>
        </div>
    </> }
}

/// Part 3: the gating factors as trained.
fn gates(rp: &Replay) -> Html {
    let fills = [
        ("pmin", cut(rp.smallest[0])), ("pmax", cut(rp.largest[0])),
        ("qmin", cut(rp.smallest[1])), ("qmax", cut(rp.largest[1])),
        ("rmin", cut(rp.smallest[2])), ("rmax", cut(rp.largest[2])),
        ("Pmin", cut(rp.d4_smallest[0])), ("Pmax", cut(rp.d4_largest[0])),
        ("Qmin", cut(rp.d4_smallest[1])), ("Qmax", cut(rp.d4_largest[1])),
        ("Rmin", cut(rp.d4_smallest[2])), ("Rmax", cut(rp.d4_largest[2])),
    ];
    html! { <>
        { p(text::GATES[0]) }
        <div class="chart">{ picture(&rp.charts[2], &format!("The gating factors of H_pre, H_post and H_res in each of the {} layers after 800 steps from the paper's start (measured, offline, replayed)", rp.depth)) }</div>
        <div class="said" role="status"><p>{ said(text::GATES[1], &fills) }</p></div>
    </> }
}

/// The summary, its numbers from the three depths' replays.
fn summary(every: &Result<Vec<Replay>, String>) -> Html {
    let Ok(rs) = every else { return html! { <ul>{ for text::SUMMARY.iter().map(|t| li(t)) }</ul> } };
    let mut fills = Vec::new();
    for (rp, d) in rs.iter().zip(DEPTHS) {
        fills.push((format!("d{d}"), cut(rp.fig(3, 1))));
        fills.push((format!("e{d}"), cut(rp.fig(4, 1))));
        fills.push((format!("m{d}"), cut(rp.fig(2, 1))));
    }
    let gains = |s: usize| rs.iter().map(|rp| cut(rp.fig(s, 4))).collect::<Vec<_>>().join(", ");
    fills.push(("dgains".into(), gains(3)));
    fills.push(("egains".into(), gains(4)));
    let fills: Vec<(&str, String)> = fills.iter().map(|(k, v)| (k.as_str(), v.clone())).collect();
    html! { <ul>{ for text::SUMMARY.iter().map(|t| html! { <li>{ said(t, &fills) }</li> }) }</ul> }
}

#[function_component(App)]
pub fn app() -> Html {
    // Where the page starts may be named in its address (lesson::link):
    // ?mode=explorer&depth=24.
    let mode = use_state(|| Mode::from_link().unwrap_or(Mode::Beginner));
    let depth = use_state(|| param("depth").and_then(|d| d.parse::<usize>().ok()).filter(|d| DEPTHS.contains(d)).unwrap_or(48));
    let live_run = use_memo((), |_| {
        let t0 = now();
        let r = run();
        if let Some(doc) = web_sys::window().and_then(|w| w.document()).and_then(|d| d.document_element()) {
            let _ = doc.set_attribute("data-xetal-ms", &format!("{:.0}", now() - t0));
        }
        r
    });
    let replayed = use_memo(*depth, |d| replay(*d));
    // The summary quotes every depth: the three replays, once.
    let every = use_memo((), |_| DEPTHS.iter().map(|d| replay(*d)).collect::<Result<Vec<_>, _>>());
    let linker = Linker::of(PROGRAM);
    let replay_linker = Linker::of(REPLAY);
    let onmode = { let mode = mode.clone(); Callback::from(move |m| mode.set(m)) };
    let ondepth = { let depth = depth.clone(); Callback::from(move |i: usize| depth.set(DEPTHS[i])) };
    let body = match (live_run.as_ref(), replayed.as_ref()) {
        (Ok(r), Ok(rp)) => html! { <>
            { part(1, "A short run, computed in your browser", live(r)) }
            { part(2, "The long runs, beside lesson D4's", recorded_runs(rp, *depth, ondepth)) }
            { part(3, "The gating factors, as trained", gates(rp)) }
        </> },
        (Err(e), _) | (_, Err(e)) => html! { <pre class="err">{ e.clone() }</pre> },
    };
    let texts = text::all();
    let per = [("per", live_run.as_ref().as_ref().map_or("?".into(), |r| show(r.counts[0])))];
    html! {
        <ContextProvider<Here> context={Here("dynamic-training".into())}>
        <header>
            { header("Dynamic training", text::LEDE) }
        </header>
        <main>
            { frame(Frame::Question, "The question", html! { <>
                { p(text::QUESTION[0]) }
                { p(text::QUESTION[1]) }
                <p class="hint">{"This page follows "}<a href="../training-at-depth/">{"Training at depth"}</a>{" and "}<a href="../dynamic-mixing/">{"Dynamic mixing"}</a>{" in the depth track. "}<a href="../welcome/">{"The welcome page"}</a>{" shows how the lessons work. A word with a dotted underline opens a plain explanation. The paper: "}<a href="https://arxiv.org/abs/2512.24880">{"arXiv:2512.24880"}</a>{"; the Python re-implementation this track follows: "}<a href="https://github.com/softwarewrighter/mHC-poc">{"mHC-poc"}</a>{"."}</p>
            </> }) }
            { frame(Frame::Background, "What you need before", html! { <>{ for text::BACKGROUND.iter().map(|t| p(t)) }</> }) }
            { frame(Frame::Rationale, "Why train the same tiny model again", p(text::RATIONALE)) }
            { frame(Frame::Purpose, "What this page is, and is not", html! { <>{ p(text::PURPOSE[0]) }<p>{ said(text::PURPOSE[1], &per) }</p></> }) }
            <section class="panel">
                <h2>{"How much to show"}</h2>
                <Switch mode={*mode} onchange={onmode} />
                <p class="note">{"Beginner and Explorer show the same parts on this page; Advanced adds the two programs and the trainer (the script that made the records). Switching keeps the depth you picked."}</p>
            </section>
            { body }
            { frame(Frame::Summary, "What this showed, and what it did not", summary(every.as_ref())) }
            { frame(Frame::Next, "Where next", html! { <>
                { p(text::NEXT) }
                <p><a class="go" href="../mhc-compared/">{"mHC compared"}</a>{" "}<a class="go" href="../">{"The catalog of lessons"}</a></p>
            </> }) }
            <section class="panel">
                <h2>{"Every idea on this page, explained simply"}</h2>
                <p class="note">{"The same explanations the underlined words open, in one place."}</p>
                { index(&texts) }
            </section>
            { when(*mode, Mode::Advanced, html! {
                <section class="panel code" id="code">
                    <h2>{"The code, for those who want it"}</h2>
                    { p(text::CODE[0]) }
                    <h3>{"The library functions the programs use"}</h3>
                    { table(PROGRAM) }
                    <h3>{"The words of X_eTaL itself that they use"}</h3>
                    { words(PROGRAM) }
                    <h3>{"The training program"}</h3>
                    { p(text::CODE[1]) }
                    { linker.block(PROGRAM) }
                    <h3>{"The replay, and the trainer"}</h3>
                    { p(text::CODE[2]) }
                    { replay_linker.block(&replay_with(*depth)) }
                    <pre class="trainer">{ include_str!("../../train/train.sh") }</pre>
                    <p class="note">{"What made this page's records (data/runs.txt):"}</p>
                    <pre class="trainer">{ RUNS }</pre>
                    <p class="note">{"What made lesson D4's (data/static-runs.txt):"}</p>
                    <pre class="trainer">{ STATIC_RUNS }</pre>
                </section>
            }) }
        </main>
        { footer() }
        </ContextProvider<Here>>
    }
}
