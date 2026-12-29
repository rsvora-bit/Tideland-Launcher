#!/bin/bash
# Runs a built Tideland Launcher.app in a throwaway HOME. Usage: macos-smoke-test.sh <path to .app>
set -euo pipefail

APP="${1:?path to .app is required}"
BIN="$APP/Contents/MacOS/tideland-launcher"
PORT=45173
HOME_DIR="$(mktemp -d)"
DATA="$HOME_DIR/Library/Application Support/TidelandLauncher"
PID=""
BLOCKER=""

cleanup() {
  for p in $PID $BLOCKER; do kill "$p" 2>/dev/null || true; done
  rm -rf "$HOME_DIR"
}
trap cleanup EXIT
fail() { echo "FAIL: $1"; cat "$HOME_DIR"/*.log 2>/dev/null || true; exit 1; }

codesign --verify --deep --strict "$APP" || fail "code signature"
[ "$(plutil -extract CFBundleShortVersionString raw "$APP/Contents/Info.plist")" = "1.0.0" ] || fail "version"
lipo "$BIN" -verify_arch arm64 x86_64 || fail "universal binary"

mkdir -p "$DATA/versions/main-abc1234/dist" "$HOME_DIR/Desktop"
echo '<html>smoke</html>' > "$DATA/versions/main-abc1234/dist/index.html"
cat > "$DATA/versions/main-abc1234/meta.json" <<'JSON'
{"id":"main-abc1234","name":"Main","version":"0.20.0","source":"branch","installedAt":"2026-12-28 12:00:00","sizeBytes":19,"branch":"main"}
JSON
echo "{\"port\":$PORT}" > "$DATA/config.json"

run() { env HOME="$HOME_DIR" "$BIN" "$@"; }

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

run --serve-only --launch=version:main-abc1234 > "$HOME_DIR/serve.log" 2>&1 & PID=$!
for _ in $(seq 1 60); do curl -fs "http://127.0.0.1:$PORT/" > "$HOME_DIR/page.html" && break; sleep 0.5; done
grep -q smoke "$HOME_DIR/page.html" || fail "game page not served"
grep -q "\"port\":$PORT" "$HOME_DIR/serve.log" || fail "JSON status line missing"
[ -d "$DATA/git-cache" ] || fail "data folder not in Application Support"
kill "$PID"; wait "$PID" 2>/dev/null || true; PID=""
curl -fs "http://127.0.0.1:$PORT/" >/dev/null && fail "port still in use after exit"
echo "OK: --serve-only served the build and released port $PORT"
