#!/bin/bash
# Runs a built launcher in a throwaway HOME. Usage: macos-smoke-test.sh <path to .dmg or .app>
# A .dmg is mounted and the app is copied out of it first, like a user installs it.
set -euo pipefail

SOURCE="${1:?path to .dmg or .app is required}"
VERSION="$(plutil -extract version raw "$(dirname "$0")/../src-tauri/tauri.conf.json")"
PORT=45173
HOME_DIR="$(mktemp -d)"
MOUNT="$HOME_DIR/mnt"
DATA="$HOME_DIR/Library/Application Support/TidelandLauncher"
PID=""
BLOCKER=""

cleanup() {
  for p in $PID $BLOCKER; do kill "$p" 2>/dev/null || true; done
  [ ! -d "$MOUNT" ] || hdiutil detach "$MOUNT" -force >/dev/null 2>&1 || true
  rm -rf "$HOME_DIR"
}
trap cleanup EXIT
fail() { echo "FAIL: $1"; cat "$HOME_DIR"/*.log 2>/dev/null || true; exit 1; }

APP="$SOURCE"
if [[ "$SOURCE" == *.dmg ]]; then
  mkdir -p "$MOUNT"
  hdiutil attach "$SOURCE" -nobrowse -readonly -mountpoint "$MOUNT" >/dev/null || fail "dmg does not mount"
  [ -L "$MOUNT/Applications" ] || fail "dmg has no Applications link"
  mkdir -p "$HOME_DIR/Applications"
  APP="$HOME_DIR/Applications/Tideland Launcher.app"
  ditto "$MOUNT/Tideland Launcher.app" "$APP"
  hdiutil detach "$MOUNT" >/dev/null && rmdir "$MOUNT"
fi
BIN="$APP/Contents/MacOS/tideland-launcher"
echo "Testing on $(uname -m), macOS $(sw_vers -productVersion)"

codesign --verify --deep --strict "$APP" || fail "code signature"
[ "$(plutil -extract CFBundleShortVersionString raw "$APP/Contents/Info.plist")" = "$VERSION" ] || fail "version is not $VERSION"
lipo "$BIN" -verify_arch arm64 x86_64 || fail "universal binary"

mkdir -p "$DATA/versions/main-abc1234/dist" "$HOME_DIR/Desktop"
echo '<html>smoke</html>' > "$DATA/versions/main-abc1234/dist/index.html"
cat > "$DATA/versions/main-abc1234/meta.json" <<'JSON'
{"id":"main-abc1234","name":"Main","version":"0.20.0","source":"branch","installedAt":"2026-12-28 12:00:00","sizeBytes":19,"branch":"main"}
JSON
echo "{\"port\":$PORT}" > "$DATA/config.json"

# exec: without it $! is a wrapping shell and killing it would leave the launcher running.
run() { exec env HOME="$HOME_DIR" "$BIN" "$@"; }

expect_code() {
  local want="$1"; shift
  local code=0
  run "$@" > "$HOME_DIR/run.log" 2>&1 & PID=$!
  for _ in $(seq 1 60); do kill -0 "$PID" 2>/dev/null || break; sleep 0.5; done
  kill -0 "$PID" 2>/dev/null && fail "$* did not exit"
  wait "$PID" || code=$?
  PID=""
  [ "$code" = "$want" ] || fail "$* returned $code instead of $want"
  echo "OK: $* -> $code"
}

expect_code 2 --serve-only --launch=nonsense
expect_code 2 --serve-only --preset=missing
expect_code 1 --serve-only --launch=version:not-installed

python3 -m http.server "$PORT" --bind 127.0.0.1 --directory "$HOME_DIR/Desktop" >/dev/null 2>&1 & BLOCKER=$!
sleep 2
expect_code 10 --serve-only --launch=version:main-abc1234
kill "$BLOCKER"; wait "$BLOCKER" 2>/dev/null || true; BLOCKER=""

# Repeated restarts on one port: every exit has to release it at once.
for round in 1 2 3; do
  run --serve-only --launch=version:main-abc1234 > "$HOME_DIR/serve.log" 2>&1 & PID=$!
  rm -f "$HOME_DIR/page.html"
  for _ in $(seq 1 60); do curl -fs "http://127.0.0.1:$PORT/" > "$HOME_DIR/page.html" && break; sleep 0.5; done
  grep -q smoke "$HOME_DIR/page.html" || fail "game page not served in round $round"
  grep -q "\"port\":$PORT" "$HOME_DIR/serve.log" || fail "JSON status line missing"
  [ -d "$DATA/git-cache" ] || fail "data folder not in Application Support"
  kill "$PID"; wait "$PID" 2>/dev/null || true; PID=""
  [ -z "$(lsof -nP -iTCP:$PORT -sTCP:LISTEN -t)" ] || fail "port still held after exit"
done
echo "OK: --serve-only served the build and released port $PORT three times"

# The window itself: stays alive, uses the test HOME and leaves no process or port behind.
run > "$HOME_DIR/gui.log" 2>&1 & PID=$!
sleep 8
kill -0 "$PID" 2>/dev/null || fail "the window exited on its own"
grep -q "\"port\"" "$DATA/config.json" || fail "config was lost"
[ -f "$DATA/versions/main-abc1234/dist/index.html" ] || fail "installed version was lost"
kill "$PID"; wait "$PID" 2>/dev/null || true
! kill -0 "$PID" 2>/dev/null || fail "launcher survived"
PID=""
echo "OK: window started, data kept, process gone"
