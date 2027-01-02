#!/bin/sh
# CatCursor verification helper (POSIX sh).
#
# Usage:
#   verify.sh doctor [run-dir]
#   verify.sh launch <run-dir>
#   verify.sh stop <run-dir>
#   verify.sh cleanup <run-dir>
#   verify.sh drive <feature> [evidence-dir]
#
# It resolves the project root from its own location, so it can be called
# from anywhere. All paths it prints are absolute.
set -u

SCRIPT_DIR=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
ROOT=${CATCURSOR_PROJECT_ROOT:-$(CDPATH= cd -- "$SCRIPT_DIR/../../../.." && pwd)}
BIN="$ROOT/build/CatCursor.app/Contents/MacOS/CatCursor"
EVID_ROOT="$ROOT/.verification/evidence"
UA_DOMAIN="com.apple.universalaccess"

say() { printf '%s\n' "$*"; }
fail() { say "FAIL $*"; FAILED=1; }
pass() { say "PASS $*"; }

# Prints "cursorFill cursorOutline cursorIsCustomized" as JSON when numeric.
# Exits 3 if one of cursorFill/cursorOutline is not a dict of numbers, which
# makes the private AX colour API raise an Objective-C exception (Rust then
# aborts with "Rust cannot catch foreign exceptions").
prefs_dump() {
  /usr/bin/python3 - "$1" "$2" <<'PY'
import json, plistlib, subprocess, sys
mode, arg = sys.argv[1], sys.argv[2]
raw = subprocess.run(["defaults", "export", "com.apple.universalaccess", "-"],
                     capture_output=True).stdout
data = {}
if raw:
    try:
        data = plistlib.loads(raw)
    except Exception:
        data = {}
out = {}
bad = []
for key in ("cursorFill", "cursorOutline"):
    v = data.get(key)
    if v is None:
        continue
    if not isinstance(v, dict):
        bad.append(key)
        continue
    for c in ("red", "green", "blue", "alpha"):
        cv = v.get(c)
        if cv is not None and (isinstance(cv, bool) or not isinstance(cv, (int, float))):
            bad.append(f"{key}.{c}")
    out[key] = {k: v[k] for k in ("red", "green", "blue", "alpha") if k in v}
c = data.get("cursorIsCustomized")
if c is not None:
    if isinstance(c, bool) or isinstance(c, (int, float)):
        out["cursorIsCustomized"] = bool(c)
    else:
        bad.append("cursorIsCustomized")
if mode == "check":
    if bad:
        print("BAD_TYPES " + " ".join(bad))
        sys.exit(3)
    print("OK")
elif mode == "dump":
    with open(arg, "w") as f:
        json.dump(out, f, sort_keys=True)
    print("DUMPED " + arg)
elif mode == "same":
    try:
        with open(arg) as f:
            a = json.load(f)
    except Exception:
        sys.exit(2)
    if a == out:
        print("SAME")
    else:
        print("DIFFERENT")
        sys.exit(1)
elif mode == "restore":
    try:
        with open(arg) as f:
            a = json.load(f)
    except Exception:
        sys.exit(2)
    for key in ("cursorFill", "cursorOutline"):
        if key in a:
            v = a[key]
            cmd = ["defaults", "write", "com.apple.universalaccess", key, "-dict"]
            for c in ("red", "green", "blue", "alpha"):
                if c in v:
                    cmd += [c, "-float", str(v[c])]
            subprocess.run(cmd, check=False)
    if "cursorIsCustomized" in a:
        subprocess.run(["defaults", "write", "com.apple.universalaccess",
                        "cursorIsCustomized", "-bool",
                        "true" if a["cursorIsCustomized"] else "false"], check=False)
    print("RESTORED")
PY
}

is_png() {
  [ -s "$1" ] && file "$1" | grep -q 'PNG image'
}

cmd_doctor() {
  run_dir=${1:-}
  FAILED=0
  say "== CatCursor doctor =="
  ver=$(sw_vers -productVersion 2>/dev/null || echo 0)
  major=${ver%%.*}
  if [ "${major:-0}" -ge 14 ] 2>/dev/null; then
    pass "macOS $ver (>= 14)"
  else
    fail "macOS $ver is older than 14"
  fi
  if [ -x "$BIN" ]; then
    size=$(stat -f %z "$BIN" 2>/dev/null || echo 0)
    pass "binary executable: $BIN ($size bytes)"
  else
    fail "missing binary $BIN - run /Volumes/E/JYW/创意项目/CatCursor/build.sh"
  fi
  if [ -f "$ROOT/build/CatCursor.app/Contents/Info.plist" ] &&
     /usr/libexec/PlistBuddy -c 'Print :CFBundleShortVersionString' \
       "$ROOT/build/CatCursor.app/Contents/Info.plist" >/dev/null 2>&1; then
    pv=$(/usr/libexec/PlistBuddy -c 'Print :CFBundleShortVersionString' \
       "$ROOT/build/CatCursor.app/Contents/Info.plist")
    pass "bundle version $pv"
  else
    fail "missing or unreadable Info.plist in build/CatCursor.app"
  fi
  if [ "$(launchctl managername 2>/dev/null || true)" = "Aqua" ] ||
     ps -axo comm= | grep -q '/WindowServer$'; then
    pass "GUI (Aqua) session present"
  else
    fail "no GUI session (WindowServer); GUI drives cannot run"
  fi
  # Render probe: offscreen Metal render of one built-in character.
  probe=$(mktemp -d "${TMPDIR:-/tmp}/catcursor-doctor.XXXXXX") || probe=""
  if [ -n "$probe" ] && [ -x "$BIN" ]; then
    CATCURSOR_DIR="$probe/data" "$BIN" --thumb tiger "$probe/probe.png" \
      >"$probe/probe.log" 2>&1
    rc=$?
    if [ $rc -eq 0 ] && is_png "$probe/probe.png"; then
      pass "render probe: --thumb tiger wrote a PNG ($(stat -f %z "$probe/probe.png") bytes)"
      if [ -f "$probe/data/catcursor.lock" ]; then :; fi
    else
      fail "render probe failed (rc=$rc): $(tail -2 "$probe/probe.log" 2>/dev/null | tr '\n' ' ')"
    fi
    rm -rf "$probe"
  else
    fail "render probe could not create a scratch directory"
  fi
  prefs_out=$(prefs_dump check x 2>/dev/null)
  if [ "$prefs_out" = "OK" ]; then
    pass "$UA_DOMAIN cursor preferences are numeric"
  else
    fail "$UA_DOMAIN cursor preferences have non-numeric values: $prefs_out (repair: defaults write $UA_DOMAIN cursorFill -dict red -float 0 green -float 0 blue -float 0 alpha -float 1; same for cursorOutline with 1s; cursorIsCustomized -bool false)"
  fi
  others=$(ps -axo pid=,comm= | grep -E '/CatCursor$' | grep -v 'grep' || true)
  own_pid=""
  if [ -n "$run_dir" ] && [ -f "$run_dir/pid" ]; then
    own_pid=$(cat "$run_dir/pid" 2>/dev/null || true)
  fi
  if [ -n "$others" ] && [ -n "$own_pid" ]; then
    others=$(printf '%s\n' "$others" | awk -v own="$own_pid" '$1 != own' || true)
  fi
  if [ -n "$others" ]; then
    say "WARN user CatCursor instance(s) running (do not drive or kill them):"
    printf '%s\n' "$others" | sed 's/^/    /'
  else
    pass "no other CatCursor instance running"
  fi
  if [ -n "$run_dir" ]; then
    if [ -f "$run_dir/pid" ]; then
      pid=$(cat "$run_dir/pid" 2>/dev/null || true)
      if [ -n "$pid" ] && kill -0 "$pid" 2>/dev/null; then
        locked=$(lsof -t "$run_dir/data/catcursor.lock" 2>/dev/null || true)
        case " $locked " in
          *" $pid "*) pass "isolated instance pid $pid holds $run_dir/data/catcursor.lock" ;;
          *) say "WARN pid $pid is alive but lsof does not list it on catcursor.lock (lock listed: ${locked:-none})" ;;
        esac
      else
        fail "pid file $run_dir/pid points to a dead process (${pid:-empty})"
      fi
    else
      fail "$run_dir has no pid file; pass the run dir created by launch"
    fi
  fi
  if [ "$FAILED" -eq 0 ]; then
    say "DOCTOR OK"
    return 0
  fi
  say "DOCTOR FAILED"
  return 1
}

cmd_launch() {
  run_dir=${1:?launch needs a run directory}
  case "$run_dir" in /*) ;; *) run_dir="$(pwd)/$run_dir" ;; esac
  mkdir -p "$run_dir/data"
  if [ -f "$run_dir/pid" ] && kill -0 "$(cat "$run_dir/pid" 2>/dev/null || echo 0)" 2>/dev/null; then
    say "FAIL run dir $run_dir already has a live instance (pid $(cat "$run_dir/pid"))"
    return 1
  fi
  # Detach into its own session so the GUI process outlives this shell.
  pid=$(CATCURSOR_DIR="$run_dir/data" /usr/bin/python3 - "$BIN" "$run_dir/launch.log" <<'PY'
import os, subprocess, sys
binp, logpath = sys.argv[1], sys.argv[2]
log = open(logpath, "wb")
p = subprocess.Popen([binp, "--background"], stdin=subprocess.DEVNULL,
                     stdout=log, stderr=subprocess.STDOUT,
                     start_new_session=True, env=dict(os.environ))
print(p.pid)
PY
)
  if [ -z "$pid" ]; then
    say "FAIL could not start isolated instance"
    return 1
  fi
  printf '%s\n' "$pid" >"$run_dir/pid"
  ready=0
  i=0
  while [ "$i" -lt 75 ]; do
    if ! kill -0 "$pid" 2>/dev/null; then break; fi
    if [ -f "$run_dir/data/catcursor.lock" ]; then
      locked=$(lsof -t "$run_dir/data/catcursor.lock" 2>/dev/null || true)
      case " $locked " in
        *" $pid "*) ready=1; break ;;
      esac
    fi
    sleep 0.1
    i=$((i + 1))
  done
  if [ "$ready" -ne 1 ]; then
    say "FAIL isolated instance did not become ready within 7.5s"
    kill -TERM "$pid" 2>/dev/null || true
    rm -f "$run_dir/pid"
    tail -5 "$run_dir/launch.log" 2>/dev/null
    return 1
  fi
  # Process survival check: still alive after a short settle.
  sleep 0.4
  if ! kill -0 "$pid" 2>/dev/null; then
    say "FAIL isolated instance exited right after becoming ready"
    rm -f "$run_dir/pid"
    return 1
  fi
  # Negative control: a second instance on the same data dir must be refused
  # by the single-instance flock and must not disturb the first one.
  CATCURSOR_DIR="$run_dir/data" "$BIN" --background >"$run_dir/duplicate.log" 2>&1 &
  p2=$!
  gone=0
  j=0
  while [ "$j" -lt 50 ]; do
    if ! kill -0 "$p2" 2>/dev/null; then gone=1; break; fi
    sleep 0.1
    j=$((j + 1))
  done
  if [ "$gone" -ne 1 ]; then
    say "FAIL duplicate instance was not refused within 5s"
    kill -TERM "$p2" 2>/dev/null || true
    kill -TERM "$pid" 2>/dev/null || true
    rm -f "$run_dir/pid"
    return 1
  fi
  wait "$p2" 2>/dev/null || true
  if ! kill -0 "$pid" 2>/dev/null; then
    say "FAIL first instance died when a duplicate was launched"
    rm -f "$run_dir/pid"
    return 1
  fi
  say "PASS single-instance lock refuses duplicate launch; first instance pid $pid survived"
  say "READY pid=$pid data=$run_dir/data log=$run_dir/launch.log"
  return 0
}

cmd_stop() {
  run_dir=${1:?stop needs a run directory}
  [ -f "$run_dir/pid" ] || { say "no pid file in $run_dir (already stopped)"; return 0; }
  pid=$(cat "$run_dir/pid" 2>/dev/null || true)
  if [ -n "$pid" ] && kill -0 "$pid" 2>/dev/null; then
    kill -TERM "$pid" 2>/dev/null || true
    i=0
    while [ "$i" -lt 30 ]; do
      kill -0 "$pid" 2>/dev/null || break
      sleep 0.1
      i=$((i + 1))
    done
    if kill -0 "$pid" 2>/dev/null; then
      kill -KILL "$pid" 2>/dev/null || true
      sleep 0.2
      if kill -0 "$pid" 2>/dev/null; then
        say "FAIL pid $pid did not exit"
        return 1
      fi
      say "STOPPED pid=$pid (SIGKILL after SIGTERM timeout)"
    else
      say "STOPPED pid=$pid (SIGTERM)"
    fi
  else
    say "STOPPED pid=${pid:-none} (already dead)"
  fi
  rm -f "$run_dir/pid"
  return 0
}

cmd_cleanup() {
  run_dir=${1:?cleanup needs a run directory}
  case "$run_dir" in
    /tmp/*|"${TMPDIR:-/tmp}"/*|"$ROOT/.verification/runs/"*) ;;
    *) say "FAIL refusing to remove $run_dir (not under a verification temp root)"; return 1 ;;
  esac
  [ -f "$run_dir/pid" ] && cmd_stop "$run_dir"
  rm -rf "$run_dir"
  # CATCURSOR_DIR runs use the shared test defaults suite; clear it so the
  # next run starts from a clean state. It is never the user's app domain.
  defaults delete local.catcursor.test >/dev/null 2>&1 || true
  say "CLEANED $run_dir"
  return 0
}

cmd_drive() {
  feature=${1:?drive needs a feature name}
  evid=${2:-}
  if [ -z "$evid" ]; then
    evid="$EVID_ROOT/$(date -u +%Y%m%dT%H%M%SZ)-$feature"
  fi
  case "$evid" in /*) ;; *) evid="$(pwd)/$evid" ;; esac
  mkdir -p "$evid"
  work=$(mktemp -d "${TMPDIR:-/tmp}/catcursor-verify.XXXXXX") || return 1
  FAILED=0
  run_iso() {
    # run_iso <name> <args...> : isolated CATCURSOR_DIR per invocation
    name=$1
    shift
    mkdir -p "$work/$name"
    CATCURSOR_DIR="$work/$name" "$BIN" "$@"
  }
  case "$feature" in
    control-centre)
      ev="$evid/control-centre-playground.png"
      run_iso cc --snapstudio "$ev" 0 0 >"$evid/control-centre.log" 2>&1
      rc=$?
      if [ $rc -eq 0 ] && is_png "$ev" && grep -q '^arrow visible:' "$evid/control-centre.log"; then
        pass "control-centre: --snapstudio 0 0 wrote PNG ($(stat -f %z "$ev") bytes)"
        grep '^arrow visible:' "$evid/control-centre.log" | sed 's/^/    /'
      else
        fail "control-centre: snapshot rc=$rc png=$(is_png "$ev" && echo yes || echo no)"
        tail -5 "$evid/control-centre.log" 2>/dev/null | sed 's/^/    /'
      fi
      run_iso audit --uilayout >"$evid/control-centre-uilayout.log" 2>&1
      rc=$?
      p=$(grep -c '^PASS layout' "$evid/control-centre-uilayout.log" || true)
      f=$(grep -c '^FAIL layout' "$evid/control-centre-uilayout.log" || true)
      if [ $rc -eq 0 ] && [ "$f" -eq 0 ] && [ "$p" -gt 0 ]; then
        pass "control-centre: --uilayout $p page-size layouts overlap-free"
      else
        fail "control-centre: --uilayout rc=$rc pass=$p fail=$f"
      fi
      ;;
    desktop-pet)
      ev="$evid/desktop-pet-tiger.png"
      run_iso pet --snappet "$ev" tiger >"$evid/desktop-pet.log" 2>&1
      rc=$?
      if [ $rc -eq 0 ] && is_png "$ev" && grep -q '^wrote ' "$evid/desktop-pet.log"; then
        pass "desktop-pet: --snappet tiger wrote PNG ($(stat -f %z "$ev") bytes)"
      else
        fail "desktop-pet: --snappet rc=$rc"
        tail -5 "$evid/desktop-pet.log" 2>/dev/null | sed 's/^/    /'
      fi
      run_iso mouse --petmouse >"$evid/desktop-pet-petmouse.log" 2>&1
      rc=$?
      if [ $rc -eq 0 ] && grep -q '^PASS overlay ignores mouse' "$evid/desktop-pet-petmouse.log"; then
        pass "desktop-pet: --petmouse PASS overlay ignores mouse"
      else
        fail "desktop-pet: --petmouse rc=$rc"
      fi
      ;;
    status-menu)
      run_iso menu --dumpmenu >"$evid/status-menu.log" 2>&1
      rc=$?
      if [ $rc -eq 0 ] && grep -q '^PASS status menu wait' "$evid/status-menu.log"; then
        pass "status-menu: --dumpmenu built the status menu and toggled wait/chase"
      else
        fail "status-menu: --dumpmenu rc=$rc"
        tail -8 "$evid/status-menu.log" 2>/dev/null | sed 's/^/    /'
      fi
      ;;
    characters)
      ev="$evid/characters-tiger-thumb.png"
      run_iso thumb --thumb tiger "$ev" >"$evid/characters-thumb.log" 2>&1
      if [ $? -eq 0 ] && is_png "$ev"; then
        pass "characters: --thumb tiger wrote PNG ($(stat -f %z "$ev") bytes)"
      else
        fail "characters: --thumb tiger produced no PNG"
      fi
      ev="$evid/characters-zodiac-dragon.png"
      run_iso dragon --char zodiac-dragon "$ev" >"$evid/characters-dragon.log" 2>&1
      if [ $? -eq 0 ] && is_png "$ev"; then
        pass "characters: --char zodiac-dragon wrote PNG ($(stat -f %z "$ev") bytes)"
      else
        fail "characters: --char zodiac-dragon produced no PNG"
      fi
      # Negative control: a missing character must be named and must not write a file.
      bad="$evid/characters-should-not-exist.png"
      rm -f "$bad"
      run_iso bad --char no-such-character "$bad" >"$evid/characters-bad-id.log" 2>&1
      if grep -q 'no such character: no-such-character' "$evid/characters-bad-id.log" && [ ! -e "$bad" ]; then
        pass "characters negative control: unknown id reported, no image written"
      else
        fail "characters negative control: unknown id was not rejected cleanly"
      fi
      run_iso logic --logictest >"$evid/characters-logictest.log" 2>&1
      rc=$?
      p=$(grep -c '^PASS' "$evid/characters-logictest.log" || true)
      f=$(grep -c '^FAIL' "$evid/characters-logictest.log" || true)
      if [ $rc -eq 0 ] && [ "$f" -eq 0 ] && [ "$p" -gt 0 ]; then
        pass "characters: --logictest $p PASS, 0 FAIL"
      else
        fail "characters: --logictest rc=$rc pass=$p fail=$f"
      fi
      ;;
    pointer-customisation)
      running=$(ps -axo pid=,comm= | grep -E '/CatCursor$' | grep -v 'grep' || true)
      if [ -n "$running" ]; then
        say "FAIL pointer-customisation: another CatCursor instance is running; quit it before touching system pointer prefs:"
        printf '%s\n' "$running" | sed 's/^/    /'
        rm -rf "$work"
        return 1
      fi
      before="$evid/universalaccess-before.json"
      prefs_dump dump "$before" >/dev/null 2>&1 || true
      trap 'prefs_dump restore "$before" >/dev/null 2>&1 || true; rm -rf "$work"' EXIT INT TERM
      run_iso cimage --cursorimage >"$evid/pointer-cursorimage.log" 2>&1
      [ $? -eq 0 ] && grep -q 'pointer image colours' "$evid/pointer-cursorimage.log" &&
        pass "pointer-customisation: --cursorimage read the live pointer image" ||
        fail "pointer-customisation: --cursorimage failed"
      run_iso csize --pointersize >"$evid/pointer-size.log" 2>&1
      [ $? -eq 0 ] && pass "pointer-customisation: --pointersize round-tripped" ||
        fail "pointer-customisation: --pointersize failed"
      run_iso cspeed --pointerspeed >"$evid/pointer-speed.log" 2>&1
      [ $? -eq 0 ] && pass "pointer-customisation: --pointerspeed round-tripped" ||
        fail "pointer-customisation: --pointerspeed failed"
      run_iso ccolor --pointercolor >"$evid/pointer-color.log" 2>&1
      if [ $? -eq 0 ] && grep -q '^PASS pointer colour' "$evid/pointer-color.log"; then
        pass "pointer-customisation: --pointercolor passed"
      else
        fail "pointer-customisation: --pointercolor failed"
        tail -6 "$evid/pointer-color.log" 2>/dev/null | sed 's/^/    /'
      fi
      if [ -f "$before" ]; then
        if prefs_dump same "$before" >/dev/null 2>&1; then
          pass "pointer-customisation: $UA_DOMAIN cursor prefs restored to their pre-run values"
        else
          fail "pointer-customisation: $UA_DOMAIN cursor prefs changed; restoring from $before"
          prefs_dump restore "$before" >/dev/null 2>&1 || true
        fi
      fi
      trap - EXIT INT TERM
      ;;
    *)
      say "FAIL unknown feature '$feature' (use control-centre, desktop-pet, status-menu, characters, pointer-customisation)"
      rm -rf "$work"
      return 1
      ;;
  esac
  rm -rf "$work"
  if [ "$FAILED" -eq 0 ]; then
    say "DRIVE OK $feature evidence=$evid"
    return 0
  fi
  say "DRIVE FAILED $feature evidence=$evid"
  return 1
}

case "${1:-}" in
  doctor) shift; cmd_doctor "$@" ;;
  launch) shift; cmd_launch "$@" ;;
  stop) shift; cmd_stop "$@" ;;
  cleanup) shift; cmd_cleanup "$@" ;;
  drive) shift; cmd_drive "$@" ;;
  *)
    say "usage: verify.sh doctor [run-dir] | launch <run-dir> | stop <run-dir> | cleanup <run-dir> | drive <feature> [evidence-dir]"
    exit 2
    ;;
esac
