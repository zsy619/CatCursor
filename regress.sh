#!/bin/zsh
# The whole regression fence, in one place.
#
# Every check here is a measurement, not an opinion. The pet is drawn by
# rules, and each of these rules can be read off the rig and compared with
# what the animal really is.
#
# Run after any change:  ./regress.sh

set -u
cd "$(dirname "$0")" || exit 1
B=./build/CatCursor.app/Contents/MacOS/CatCursor
# Isolated runs share the verification-only defaults suite; clear it so a
# previous run cannot leak state (e.g. enabled/wait flags) into dumpmenu.
defaults delete local.catcursor.test >/dev/null 2>&1 || true
fail=0

run() {
  local name="$1"; shift
  local out rc last
  out=$("$@" 2>&1); rc=$?
  last=$(printf '%s\n' "$out" | grep -E '^(PASS|FAIL|characters with)' | tail -1)
  if [[ $rc -eq 0 ]]; then
    printf '  PASS  %-14s %s\n' "$name" "$last"
  else
    printf '  FAIL  %-14s %s\n' "$name" "$last"
    printf '%s\n' "$out" | grep -E '^    ' | head -8
    fail=1
  fi
}

echo "== CatCursor regression =="
run layoutcheck  $B --layoutcheck
run framingcheck $B --framingcheck
run anatomy     $B --anatomy
run skeletoncheck $B --skeletoncheck
run contentcheck  $B --contentcheck
run rangeofmotion $B --rangeofmotion
run motioncoverage $B --motioncoverage
run contactcheck $B --contactcheck
run blendcheck    $B --blendcheck
run secondarycheck $B --secondarycheck
run renderregistry $B --renderregistry
run undulate    $B --undulate
run multileg    $B --multileg
run stance      $B --stance
run hooves      $B --hooves
run features    $B --features
run air         $B --air
run uicheck    $B --uicheck
run uicolors   $B --uicolors
# Run the layout audit in an isolated data folder so the instance lock held
# by a running installed app cannot make the check exit early without auditing.
rm -rf /tmp/catcursor-uilayout && mkdir -p /tmp/catcursor-uilayout
run uilayout   env CATCURSOR_DIR=/tmp/catcursor-uilayout $B --uilayout
run benchlive  $B --bench-live 20
# The pointer checks below write to the user's own system preferences and
# put them back at the end. A run that is interrupted in between leaves the
# pointer changed, so they only run when asked for explicitly.
restore_system() {
  $B --pointersize >/dev/null 2>&1 || true
}
if [[ "${1:-}" == "--system" ]]; then
  trap restore_system EXIT INT TERM
  run pointercolor $B --pointercolor
  run pointerspeed $B --pointerspeed
  run cursorimage $B --cursorimage
  run measure     $B --measure summary
  run bench       $B --bench 40
  run pointersize $B --pointersize
  trap - EXIT INT TERM
else
  printf '  SKIP  %-14s pass --system to run the checks that touch system preferences\n' "pointer*"
  run measure     $B --measure summary
  run bench       $B --bench 40
fi

rm -rf /tmp/catcursor-logictest && mkdir -p /tmp/catcursor-logictest
out=$(CATCURSOR_DIR=/tmp/catcursor-logictest $B --logictest 2>&1)
p=$(printf '%s\n' "$out" | grep -c '^PASS')
f=$(printf '%s\n' "$out" | grep -c '^FAIL')
if [[ "$f" == "0" ]]; then
  printf '  PASS  %-14s %s checks\n' "logictest" "$p"
else
  printf '  FAIL  %-14s %s passed, %s failed\n' "logictest" "$p" "$f"
  printf '%s\n' "$out" | grep '^FAIL' | head -8
  fail=1
fi

rm -rf /tmp/catcursor-dumpmenu && mkdir -p /tmp/catcursor-dumpmenu
out=$(CATCURSOR_DIR=/tmp/catcursor-dumpmenu $B --dumpmenu 2>&1)
if [[ $? -eq 0 ]] && printf '%s\n' "$out" | grep -q '^PASS status menu wait'; then
  printf '  PASS  %-14s %s\n' "dumpmenu" "status menu wait"
else
  printf '  FAIL  %-14s see dumpmenu output\n' "dumpmenu"
  printf '%s\n' "$out" | head -12
  fail=1
fi

rm -rf /tmp/catcursor-petmouse && mkdir -p /tmp/catcursor-petmouse
out=$(CATCURSOR_DIR=/tmp/catcursor-petmouse $B --petmouse 2>&1)
if [[ $? -eq 0 ]] && printf '%s\n' "$out" | grep -q '^PASS overlay ignores mouse'; then
  printf '  PASS  %-14s %s\n' "petmouse" "overlay ignores mouse"
else
  printf '  FAIL  %-14s see petmouse output\n' "petmouse"
  printf '%s\n' "$out" | head -12
  fail=1
fi

rm -rf /tmp/catcursor-selftest && mkdir -p /tmp/catcursor-selftest
if CATCURSOR_DIR=/tmp/catcursor-selftest $B --selftest /tmp/catcursor-selftest >/tmp/catcursor-selftest.log 2>&1; then
  printf '  PASS  %-14s snapshots in /tmp/catcursor-selftest\n' "selftest"
else
  printf '  FAIL  %-14s see /tmp/catcursor-selftest.log\n' "selftest"
  fail=1
fi

rm -rf /tmp/catcursor-snapstudio && mkdir -p /tmp/catcursor-snapstudio
if CATCURSOR_DIR=/tmp/catcursor-snapstudio $B --snapstudio /tmp/catcursor-snapstudio/studio.png 0 0 >/tmp/catcursor-snapstudio.log 2>&1 \
  && [[ -s /tmp/catcursor-snapstudio/studio.png ]]; then
  printf '  PASS  %-14s /tmp/catcursor-snapstudio/studio.png\n' "snapstudio"
else
  printf '  FAIL  %-14s see /tmp/catcursor-snapstudio.log\n' "snapstudio"
  fail=1
fi

if [[ -f "$HOME/.cargo/env" ]]; then
  source "$HOME/.cargo/env"
fi
if cargo test --quiet >/tmp/catcursor-cargotest.log 2>&1; then
  printf '  PASS  %-14s follower unit tests\n' "cargotest"
else
  printf '  FAIL  %-14s see /tmp/catcursor-cargotest.log\n' "cargotest"
  fail=1
fi

echo
if [[ $fail -eq 0 ]]; then echo "ALL GREEN"; else echo "SOMETHING FAILED"; fi
exit $fail
