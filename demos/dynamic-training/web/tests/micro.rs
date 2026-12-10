//! The page's model natively: the live run is the command line's
//! program, its gradient checked; it begins exactly as its offline
//! record; the records say what the page says of them; nothing on the
//! page goes unexplained.

use dynamic_training_web::micro::{recorded, replay, run, FIELDS, LIVE_L, LIVE_STEPS, PRINTED, STEPS};

#[test]
fn the_page_runs_the_command_lines_program() {
    assert_eq!(include_str!("../../reg/cli-dynamic-training.out").lines().filter(|l| !l.starts_with("drawn ")).count(), PRINTED);
    let r = run().unwrap();
    assert!(r.checks.iter().all(|c| c.ok), "{:?}", r.checks);
    assert_eq!(r.summary, "3 checks, all passed");
    assert_eq!(r.record.steps(), LIVE_STEPS);
    assert_eq!(r.gates.len(), LIVE_L * 3);
    // The numbers trained: 1075 per layer, 256 in the embeddings.
    assert_eq!(r.counts, [1075.0, 256.0, 4.0 * 1075.0 + 256.0]);
}

#[test]
fn the_live_run_begins_as_its_record() {
    let r = run().unwrap();
    let rec = recorded(LIVE_L).unwrap();
    assert_eq!(rec.steps(), STEPS);
    for t in 1..=LIVE_STEPS {
        for k in 0..FIELDS {
            assert_eq!(r.record.at(t, k), rec.at(t, k), "step {t} field {k}");
        }
    }
}

#[test]
fn the_records_say_what_the_page_says() {
    let guess = 16f64.ln();
    // At 12 layers all five learned.
    let r12 = replay(12).unwrap();
    for s in 0..5 {
        assert!(r12.fig(s, 1) < 0.01, "12 layers, run {s}");
    }
    // At 24 the dynamic run from the paper's start did not learn the
    // task (its loss fell to under 2 and rose again); the others did.
    let r24 = replay(24).unwrap();
    assert!(r24.fig(3, 1) > 2.0 && r24.fig(3, 1) < guess && r24.fig(3, 2) < 2.0);
    for s in [0, 1, 2, 4] {
        assert!(r24.fig(s, 1) < 0.01, "24 layers, run {s}");
    }
    // At 48 the dynamic run from the paper's start and the plain skip
    // ended at guessing evenly, their gradients near 0; HC, static mHC
    // and the dynamic run from lesson D4's start learned.
    let r48 = replay(48).unwrap();
    for s in [0, 3] {
        assert!((r48.fig(s, 1) - guess).abs() < 1e-6, "48 layers, run {s}");
        assert!(r48.fig(s, 3) < 1e-5);
    }
    for s in [1, 2, 4] {
        assert!(r48.fig(s, 1) < 0.01);
    }
    // The dynamic runs' gains stayed within a few hundredths of 1; no NaN.
    for rp in [&r12, &r24, &r48] {
        assert!((rp.fig(3, 4) - 1.0).abs() < 0.05 && (rp.fig(4, 4) - 1.0).abs() < 0.05);
        assert!((0..5).all(|s| rp.fig(s, 6) == 0.0));
        assert_eq!(rp.gates.len(), rp.depth * 3);
        // Moved both ways from 0.01, from both starts.
        assert!((0..3).all(|k| rp.smallest[k] < 0.0 && rp.largest[k] > 0.01 && rp.d4_smallest[k] < 0.0 && rp.d4_largest[k] > 0.01));
    }
}

#[test]
fn nothing_on_the_page_goes_unexplained() {
    use dynamic_training_web::micro::{PROGRAM, REPLAY};
    use dynamic_training_web::text;
    use lesson::eli5::missing;
    use lesson::explain::{calls, definition, unexplained};
    assert_eq!(missing(&text::all()), Vec::<String>::new());
    for prog in [PROGRAM, REPLAY] {
        assert_eq!(unexplained(prog), Vec::<String>::new());
        for (lib, name) in calls(prog) {
            assert!(definition(&lib, &name).is_some(), "no definition of {lib} {name}");
        }
    }
    for t in text::all() {
        assert_eq!(lesson::narrate::forbidden(t), Vec::<&str>::new(), "{t}");
    }
}
