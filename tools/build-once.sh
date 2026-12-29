#!/usr/bin/env bash
# build-once.sh - one heavy job at a time on this machine; Engineer -> Tester -> PM share one build.
# Mỗi thời điểm chỉ một việc nặng chạy trên máy; Engineer -> Tester -> PM dùng chung một bản build.
#
#   build-once.sh build       reuse the stored build for this source; build and store it only if missing
#   build-once.sh get         reuse only, never builds; exit 3 if there is no stored build (Tester)
#   build-once.sh run CMD...  run any other heavy command (dev build, full test suite) under the same lock
#   build-once.sh status      show the build key, whether it is stored, and who holds the lock
#
# Environment: BUILD_ROLE (name in the log), BUILD_PROFILE (default "default"),
#   BUILD_WAIT (seconds to wait for the lock, default 1800), BUILD_KEEP (builds kept per repo, default 10),
#   BUILD_HOME (default ~/.cache/build-once; must be the same for every role).
# Exit codes: 3 no stored build, 4 uncommitted or changed source, 5 bad config, 6 stored build corrupted,
#   75 lock wait timed out; otherwise the exit code of the command.
# Needs: git, tar, perl, and shasum or sha256sum. Local machine only, not a network drive.
set -euo pipefail

say() { echo "build-once: $*" >&2; }
die() { local code=$1; shift; say "$*"; exit "$code"; }
sha() { if command -v shasum >/dev/null; then shasum -a 256; else sha256sum; fi | cut -d' ' -f1; }

cmd=${1:-}; [ $# -gt 0 ] && shift
case "$cmd" in build|get|run|status) ;; *) die 5 "usage: build-once.sh build|get|status|run CMD..." ;; esac

HOME_DIR=${BUILD_HOME:-$HOME/.cache/build-once}
ROLE=${BUILD_ROLE:-unknown}
PROFILE=${BUILD_PROFILE:-default}
HOLDER="$HOME_DIR/holder"
mkdir -p "$HOME_DIR"

# The kernel drops this lock when the process ends, so a crashed agent never leaves a stale lock.
lock() {
  [ -z "${BUILD_LOCK_HELD:-}" ] || return 0      # called from inside "run", the lock is already ours
  exec 9>>"$HOME_DIR/machine.lock"
  local code=0
  perl -e 'use Fcntl ":flock"; open(my $f, ">&=", 9) or exit 1;
    exit 0 if flock($f, LOCK_EX|LOCK_NB);
    print STDERR "build-once: machine busy, waiting. Holder: $ARGV[1]\n";
    $SIG{ALRM} = sub { exit 75 }; alarm $ARGV[0];
    exit(flock($f, LOCK_EX) ? 0 : 1);' "${BUILD_WAIT:-1800}" "$(cat "$HOLDER" 2>/dev/null || echo '?')" || code=$?
  [ "$code" = 0 ] || die "$code" "did not get the build lock; report it, do not build outside this script"
  echo "$ROLE, pid $$, since $(date '+%F %T'), $PWD" >"$HOLDER"
  trap 'rm -f "$HOLDER"' EXIT
  export BUILD_LOCK_HELD=1
}

# A small parent process keeps the lock until the command ends, even if this script is killed with -9.
# The command itself does not inherit the lock, so a background daemon it starts cannot keep it.
guard() {
  perl -e 'use POSIX (); my $p = fork; exit 126 unless defined $p;
    if (!$p) { POSIX::close(9); exec { $ARGV[0] } @ARGV; print STDERR "build-once: cannot run $ARGV[0]\n"; POSIX::_exit(127) }
    waitpid $p, 0; exit($? & 127 ? 128 + ($? & 127) : $? >> 8);' -- "$@"
}

if [ "$cmd" = run ]; then
  [ $# -gt 0 ] || die 5 "run needs a command"
  lock
  code=0; guard "$@" || code=$?
  exit "$code"
fi

ROOT=$(git rev-parse --show-toplevel); cd "$ROOT"
[ -f build-once.conf ] || die 5 "build-once.conf not found in $ROOT"
BUILD_CMD= BUILD_OUT= BUILD_IGNORE= BUILD_TOOLCHAIN=
. ./build-once.conf
[ -n "$BUILD_CMD" ] && [ -n "$BUILD_OUT" ] || die 5 "BUILD_CMD and BUILD_OUT are required"
IGNORE=${BUILD_IGNORE:-'^$'}
for out in $BUILD_OUT; do           # these paths get deleted and replaced, so check them first
  case "/$out/" in //*|*/../*|*/./*|*/.git/*) die 5 "BUILD_OUT must be a path inside the repo: $out" ;; esac
  [ -z "$(git ls-files -- "$out")" ] || die 5 "BUILD_OUT contains files tracked by git: $out"
  part=
  for step in $(echo "$out" | tr / ' '); do
    part="$part$step"; [ ! -L "$part" ] || die 5 "BUILD_OUT must not go through a symlink: $part"; part="$part/"
  done
  git check-ignore -q "$out" || git check-ignore -q "$out/" || die 5 "BUILD_OUT must be git-ignored: $out"
done

# Only delete outputs this script made. Anything else (node_modules, .venv, data) could not be recovered from git.
OWNED="$(cd "$(git rev-parse --git-dir)" && pwd -P)/build-once-owned"
check_out() {
  local out; for out in $BUILD_OUT; do
    [ ! -e "$out" ] || grep -qxF -- "$out" "$OWNED" 2>/dev/null ||
      die 5 "$out already exists and was not made by this script; check it, then move it away yourself"
  done
}
clear_out() {
  check_out
  local out; for out in $BUILD_OUT; do rm -rf "./$out"; grep -qxF -- "$out" "$OWNED" 2>/dev/null || echo "$out" >>"$OWNED"; done
}

# Worktrees of one repo share a store because they share the same .git folder.
STORE="$HOME_DIR/$(cd "$(git rev-parse --git-common-dir)" && pwd -P | sha | cut -c1-12)"

# The key comes from file contents, not the commit: a docs-only commit or a merge that adds nothing keeps it.
make_key() {
  { git ls-tree -r HEAD | IGNORE="$IGNORE" awk -F'\t' '$2 !~ ENVIRON["IGNORE"]'
    echo "$BUILD_CMD|$BUILD_OUT|$PROFILE|$(uname -sm)"
    if [ -n "$BUILD_TOOLCHAIN" ]; then bash -c "$BUILD_TOOLCHAIN"; fi
  } | sha | cut -c1-16
}
dirty() { git status --porcelain --untracked-files=all --no-renames | cut -c4- | IGNORE="$IGNORE" awk '$0 !~ ENVIRON["IGNORE"]'; }
clean() { [ -z "$(dirty)" ] || die 4 "commit these files first, a shared build must match a commit: $(dirty | head -5 | tr '\n' ' ')"; }

KEY=$(make_key); DIR="$STORE/$KEY"

reuse() {
  [ -f "$DIR/manifest" ] || return 1
  local want; want=$(sed -n 's/^sha256: //p' "$DIR/manifest")
  [ "$(sha <"$DIR/build.tar")" = "$want" ] || die 6 "stored build $KEY is corrupted; delete $DIR and build again"
  clear_out
  tar -xf "$DIR/build.tar" || die 6 "could not unpack stored build $KEY"
  echo "$(date '+%F %T') $ROLE reused" >>"$DIR/used-by"
  echo "REUSED key=$KEY sha256=$want"; cat "$DIR/manifest"
}

case "$cmd" in
status)
  echo "key: $KEY"
  if [ -f "$DIR/manifest" ]; then cat "$DIR/manifest"; cat "$DIR/used-by" 2>/dev/null || true; else echo "stored: no"; fi
  [ -z "$(dirty)" ] || echo "uncommitted: yes (build and get will refuse)"
  echo "last lock holder: $(cat "$HOLDER" 2>/dev/null || echo none)" ;;
get)
  clean
  reuse || die 3 "no stored build for key $KEY; return the handoff to the Engineer, do not build it yourself" ;;
build)
  clean
  if reuse; then exit 0; fi
  lock
  if reuse; then exit 0; fi         # someone built it while we were waiting
  say "building $KEY as $ROLE"
  clear_out
  code=0; guard bash -c "$BUILD_CMD" >&2 || code=$?
  [ "$code" = 0 ] || die "$code" "build failed, nothing stored"
  clean; [ "$(make_key)" = "$KEY" ] || die 4 "source changed during the build, nothing stored"
  mkdir -p "$STORE"; TMP=$(mktemp -d "$STORE/tmp.XXXXXX")
  # shellcheck disable=SC2086
  tar -cf "$TMP/build.tar" $BUILD_OUT || die 5 "BUILD_OUT not produced: $BUILD_OUT"
  SUM=$(sha <"$TMP/build.tar")
  printf 'key: %s\ncommit: %s\nprofile: %s\nbuilt-by: %s\nbuilt-at: %s\nsha256: %s\n' \
    "$KEY" "$(git rev-parse HEAD)" "$PROFILE" "$ROLE" "$(date '+%F %T')" "$SUM" >"$TMP/manifest"
  rm -rf "$DIR"; mv "$TMP" "$DIR"
  # keep the newest builds only
  ls -1dt "$STORE"/*/ | tail -n +"$((${BUILD_KEEP:-10} + 1))" | while IFS= read -r old; do rm -rf "$old"; done
  echo "BUILT key=$KEY sha256=$SUM"; cat "$DIR/manifest" ;;
esac
