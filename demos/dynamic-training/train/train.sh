#!/usr/bin/env bash
# The offline runs of experiment D5b: mHC with the paper's dynamic
# tables, 800 steps each, from the paper's start at 4, 12, 24 and 48
# layers and from lesson D4's start at 12, 24 and 48, by the same
# program the page runs (dynamic-training.xtl) with its settings
# changed: the depth (L), the start (d4), the steps, and no gradient
# check (the page's run checks it). Each run's record (a row a step: loss,
# gradient size, forward gain, backward gain, proxy, NaN or infinite)
# goes to data/dynamic-L.txt (lesson D4's start: data/d4start-L.txt),
# and the gating factors as trained (a layer a row: alpha_pre,
# alpha_post, alpha_res) to data/gates-L.txt (data/d4gates-L.txt);
# data/runs.txt says what made them. The 4-layer run is the page's own
# run continued: the page sets its first steps beside it. Nothing is
# random: a rerun gives the same files.
#   demos/dynamic-training/train/train.sh [RUN ...]   (default: all seven;
#   a run is dynamic-L or d4start-L)
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
root="$(cd "$here/../.." && pwd)"
xetal="$("$root/scripts/xetal-ml.sh")"
export XETAL_PATH="$("$root/scripts/libpath.sh")"
steps=800
runs=("$@")
[ ${#runs[@]} -gt 0 ] || runs=(dynamic-48 d4start-48 dynamic-24 d4start-24 dynamic-12 d4start-12 dynamic-4)
work="$(mktemp -d)"; trap 'rm -rf "$work"' EXIT
one() {
  local run="$1" kind="${1%-*}" depth="${1##*-}" d4 gates
  case "$kind" in
    dynamic) d4=0.0; gates=gates ;;
    d4start) d4=1.0; gates=d4gates ;;
    *) echo "train: no run $run" >&2; return 1 ;;
  esac
  sed -e "s/^L := 4$/L := $depth/" -e "s/^steps := 5$/steps := $steps/" -e "s/^checks := 6$/checks := 0/" \
      -e "s/^d4 := 0.0$/d4 := $d4/" "$here/dynamic-training.xtl" > "$work/$run.xtl"
  local start=$SECONDS
  (cd "$work" && "$xetal" run --seed 1 "$run.xtl") > "$work/out-$run.txt"
  sed -n 1p "$work/out-$run.txt" > "$here/data/$run.txt"
  sed -n 2p "$work/out-$run.txt" > "$here/data/$gates-$depth.txt"
  echo "train: $run, $steps steps, $((SECONDS - start)) s"
}
pids=()
for r in "${runs[@]}"; do one "$r" & pids+=($!); done
for p in "${pids[@]}"; do wait "$p"; done
{
  echo "# The offline runs of dynamic-training: train/train.sh, from dynamic-training.xtl."
  echo "steps = $steps"
  echo "xetal_ml = $(cat "$root/XETAL_ML_COMMIT")"
  echo "xetal_libraries = $(cat "$root/XETAL_LIBRARIES_COMMIT")"
  echo "program = $(git -C "$root" hash-object "$here/dynamic-training.xtl")"
} > "$here/data/runs.txt"
