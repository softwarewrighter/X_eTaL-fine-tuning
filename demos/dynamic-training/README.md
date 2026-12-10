# Dynamic training

Lesson D4 trained a tiny model with mHC's mixing tables fixed per
layer. The mHC paper (Xie and others,
[arXiv:2512.24880](https://arxiv.org/abs/2512.24880), eq. 7 to 9)
makes them afresh from every input, as lesson D5 showed for one layer.
This experiment trains the same model on the same task with the
paper's tables, at 4, 12, 24 and 48 layers, from the paper's start
and from lesson D4's, and sets the records beside lesson D4's.

Live: [the Dynamic training page](https://softwarewrighter.github.io/X_eTaL-fine-tuning/dynamic-training/)

## The question

Does a deep stack still learn when every layer's mixing tables depend
on the input, and does anything break on the way? Lesson D4 answered
that for tables fixed per layer; the paper's form adds a calculation,
its weights and its gradient to every layer, so the earlier answer
does not carry over by itself.

## Background

- The task and the model are lesson D4's: 16 tokens, each to be
  followed by the next; an embedding into 4 streams of 8; L layers
  with a block 8 -> 16 -> 8 (GELU); the streams averaged, scaled to
  size 1 and scored; cross-entropy. Guessing evenly gives 2.77.
- The tables are lesson D5's: for each token in each layer the state
  is flattened, RMS-normalized and projected by phi (32 x 24); each
  group is gated (gating factors from 0.01) and biased (the Python's
  static start); then H_pre = sigmoid, H_post = 2 sigmoid, H_res = 20
  rounds of Sinkhorn-Knopp of the exponential.
- Two starts. The paper's (biases of H_pre and H_post at 0): H_pre
  gives each stream a weight of a half, so the block sees twice the
  streams' average, and H_post gives every stream the block's whole
  output. Lesson D4's (`d4 := 1.0`): H_pre's biases ln(1/3), a quarter
  each, and H_post's ln(w / (2 - w)) for lesson D4's shares w, which
  add up to 1. H_res's biases are 2 I - 1 in both.
- The gradient comes from X_eTaL-ML's HC library (`hc:b_ackTop`,
  `hc:b_ackBottom`, `hc:d_ynamicBack`; ask FM13); the block's own is
  written out. The program checks it against central differences.
- The long runs (800 steps; about 4, 11, 22 and 43 minutes at 4, 12,
  24 and 48 layers on the author's laptop) are trained offline by
  `train/train.sh` (seven runs: the paper's start at four depths,
  lesson D4's at three) and replayed; the page computes 5 steps at 4 layers, which begin exactly
  as the 4-layer record. Lesson D4's nine records are copied into
  `data/` with what made them (`data/static-runs.txt`).

## The program

`dynamic-training.xtl`, the heart of one layer for one token:

```
(Hp, Hq, Hr) := th3 hc:d_ynamic X
(X2, _, _) := ('{ m -> r_avel (act:g_elu ((1 c_at D) r_eshape m) nn:d_ense W1) nn:d_ense W2 }, Hp, Hq, Hr) hc:l_ayer X
```

and on the way back:

```
(dXres, df, dHres, dHpost) := (Hq, Hr) hc:b_ackTop (X, f, ...)
(dXpre, dHpre) := Hp hc:b_ackBottom (X, dm)
(da, dphi, (dbp, dbq, dbr), dXt) := th3 hc:d_ynamicBack (X, dHpre, dHpost, dHres)
```

`replay.xtl` reads the two dynamic records at one depth and lesson
D4's three and draws the loss, the gradient size and the gating
factors as trained, with seven figures per run.

## How it works

Read right to left. `hc:d_ynamic` gives a token's three tables from
its state; `hc:l_ayer` runs the block (passed as a lambda) on the
state weighted by H_pre and gives the next state `H_res X + H_post' f`.
Backward, `hc:b_ackTop` splits the gradient above the block,
the block's gradient is written out, `hc:b_ackBottom` takes it below
the block, and `hc:d_ynamicBack` carries it through the tables to the
gating factors, phi, the biases and the state. A layer's gradient adds
up over the 16 tokens. Adam (`op:a_dam`) steps every weight.

## Run it

```bash
just run dynamic-training                 # the page's run: 4 layers, 5 steps, checked
just run dynamic-training replay.xtl      # the records at 48 layers, beside lesson D4's
just train dynamic-training               # the four offline runs (about 40 minutes)
just test-demo dynamic-training           # its baselines, native and wasm tests, the page
```

## Summary

Measured, one task, one rate. From lesson D4's start, mHC with dynamic
tables learned at 12, 24 and 48 layers (losses after 800 steps 0.0028,
0.0027, 0.0027), as it did with static tables. From the paper's start
it learned at 12 layers (0.0032) and not at 24 (2.54; it fell to 1.99
and rose again) or 48 (2.7726, guessing evenly, its gradient near 0,
as the plain skip's did at 48 in lesson D4). The two runs at a depth
differ only in their starting biases, so on this task the start, not
the dynamic form, decided whether the deeper runs learned; which part
of the paper's start does it is not shown. The tokens' composite gains
stayed within two hundredths of 1; no run had a NaN event. Next: mHC
compared.

## Workarounds

None: ask FM13 (X_eTaL-ML's HC library) has landed and is used. The
block's own backward pass is written out, as in lesson D4 (it is the
model's, not the library's). The library's dynamic form is mHC's; the
paper's dynamic HC is not shown.
