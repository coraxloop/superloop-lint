#!/bin/bash
# Standalone linter gate. Run from the repository root.
set -u
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target}"
export TMPDIR="${TMPDIR:-$PWD/tmp}"
export GIT_CEILING_DIRECTORIES="$TMPDIR"
mkdir -p "$CARGO_TARGET_DIR" "$TMPDIR"
CG="/sys/fs/cgroup$(cut -d: -f3 /proc/self/cgroup | head -n 1)"
sample() {
  awk '{printf "cpu.%s=%s ", $1, $2}' "$CG/cpu.stat" 2>/dev/null
  for r in cpu memory io; do
    awk -v r="$r" '{t=$NF; sub("total=","",t); printf "%s.psi.%s.avg10=%s %s.psi.%s.total=%s ", r, $1, substr($2,7), r, $1, t}' "$CG/$r.pressure" 2>/dev/null
  done
  for f in memory.current memory.peak; do
    [ -r "$CG/$f" ] && printf '%s=%s ' "$f" "$(cat "$CG/$f")"
  done
  printf 'load1=%s\n' "$(cut -d' ' -f1 /proc/loadavg)"
}
deltas() {
  awk -v a="$1" -v b="$2" 'BEGIN{
    n=split(a,x," "); for(i=1;i<=n;i++){split(x[i],kv,"="); s[kv[1]]=kv[2]}
    m=split(b,y," "); for(i=1;i<=m;i++){split(y[i],kv,"="); k=kv[1];
      if (k ~ /^cpu\.(usage|user|system|throttled)_usec$|^cpu\.nr_|\.total$/) printf "%s=%d ", k, kv[2]-s[k]}
    print ""}'
}
RESULTS=""
FAILED=0
battery() {
  local name=$1; shift
  local s0 s1 t0 t1 rc
  s0=$(sample); t0=$(date +%s.%N)
  echo "BATTERY-START name=$name at=$(date -u +%FT%TZ) cmd=$*"
  echo "CGROUP-START name=$name scope=$CG (shared by this session's processes) $s0"
  TIMEFORMAT="PROCESS-CPU name=$name real=%R user=%U sys=%S"
  time "$@"; rc=$?
  t1=$(date +%s.%N); s1=$(sample)
  echo "CGROUP-END name=$name $s1"
  echo "CGROUP-DELTA name=$name $(deltas "$s0" "$s1")"
  echo "BATTERY-END name=$name exit=$rc wall_s=$(awk -v a="$t0" -v b="$t1" 'BEGIN{printf "%.1f", b-a}') at=$(date -u +%FT%TZ)"
  RESULTS="$RESULTS $name=$rc"
  if [ "$rc" -ne 0 ]; then FAILED=1; fi
  return 0
}
R0=$(sample); T0=$(date +%s.%N)
echo "ROUND-START rev=$(git rev-parse HEAD) at=$(date -u +%FT%TZ) host=$(hostname) cgroup=$CG"
echo "CGROUP-START name=round scope=$CG $R0"
rustc -Vv
cargo -V
python3 --version
cargo deny --version || exit 1
[ -f deny.toml ] || { echo "Missing deny.toml" >&2; exit 1; }
case "$#:${1-}" in
  0:)
    cargo generate-lockfile || {
      echo "To build a Cargo.lock you reviewed, run ci/gate.sh --locked." >&2
      exit 1
    }
    ;;
  1:--locked)
    if [ ! -s Cargo.lock ] || [ ! -f Cargo.lock ]; then
      echo "Put a nonempty reviewed Cargo.lock in the checkout root." >&2
      exit 1
    fi
    cargo fetch --locked || {
      echo "Check the error above and keep --locked. If Cargo.lock needs updating, run chmod u+w Cargo.lock, then cargo update --workspace to keep versions that still fit. Review the changes and run chmod a-w Cargo.lock before retrying." >&2
      exit 1
    }
    ;;
  *) echo "Usage: ci/gate.sh [--locked]" >&2; exit 1 ;;
esac
sha256sum Cargo.lock || exit 1
cargo deny --locked --workspace check advisories sources || exit 1
cargo metadata --locked --no-deps --format-version 1 | python3 -c '
import json, sys
data = json.load(sys.stdin)
reasons = (data["metadata"] or {}).get("admissions", {})
names = {d["name"] for p in data["packages"] for d in p["dependencies"]
         if (d["source"] or "").startswith(("registry+", "sparse+"))}
bad = sorted(n for n in names if not reasons.get(n, "").strip()) + sorted(set(reasons) - names)
sys.exit("Missing or unused dependency reasons in [workspace.metadata.admissions] of Cargo.toml: " + ", ".join(bad) if bad else None)' || exit 1
git grep -n '^[[:space:]]*[^#[:space:]].*# HOLD ' -- '*Cargo.toml'; [ "$?" -le 1 ] || exit 1
battery fmt cargo fmt --all -- --check
battery clippy cargo clippy --locked --workspace --all-targets -- -D warnings
battery doc env RUSTDOCFLAGS=-Dwarnings cargo doc --locked --workspace --no-deps
battery tests cargo test --locked --workspace --no-fail-fast --profile gate
battery build cargo build --locked --release -p superloop-lint
LINTER="$CARGO_TARGET_DIR/release/superloop-lint"
if [[ "$RESULTS" == *" build=0" ]] && [ -x "$LINTER" ]; then
  battery self-check "$LINTER" check --root .
  mapfile -d '' MARKDOWN < <(git ls-files -z '*.md')
  battery self-fmt "$LINTER" fmt --check "${MARKDOWN[@]}"
else
  RESULTS="$RESULTS self-check=not-run self-fmt=not-run"
  FAILED=1
fi
R1=$(sample); T1=$(date +%s.%N)
echo "CGROUP-END name=round $R1"
echo "CGROUP-DELTA name=round $(deltas "$R0" "$R1")"
echo "ROUND-END results:$RESULTS wall_s=$(awk -v a="$T0" -v b="$T1" 'BEGIN{printf "%.1f", b-a}') at=$(date -u +%FT%TZ)"
exit "$FAILED"
