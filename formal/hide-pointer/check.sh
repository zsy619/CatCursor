#!/bin/zsh
# Model-check hide-pointer restore. One command, pinned TLC 1.7.4 / TLA+ tools 2.19.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")" && pwd)"
JAR="$ROOT/tla2tools.jar"
JAR_URL="https://github.com/tlaplus/tlaplus/releases/download/v1.7.4/tla2tools.jar"
JAR_SHA="936a262061c914694dfd669a543be24573c45d5aa0ff20a8b96b23d01e050e88"
OUT="${TMPDIR:-/tmp}/catcursor-hide-pointer-tlc"

java_bin() {
  if [[ -x /opt/homebrew/opt/openjdk@21/bin/java ]]; then
    echo /opt/homebrew/opt/openjdk@21/bin/java
    return
  fi
  if [[ -x /usr/local/opt/openjdk@21/bin/java ]]; then
    echo /usr/local/opt/openjdk@21/bin/java
    return
  fi
  if command -v java >/dev/null 2>&1 && java -version >/dev/null 2>&1; then
    command -v java
    return
  fi
  echo "No Java runtime. Install one, for example: brew install openjdk@21" >&2
  exit 2
}

JAVA="$(java_bin)"

if [[ ! -f "$JAR" ]]; then
  echo "Downloading tla2tools.jar v1.7.4"
  curl -fsSL -o "$JAR" "$JAR_URL"
fi

got="$(shasum -a 256 "$JAR" | awk '{print $1}')"
if [[ "$got" != "$JAR_SHA" ]]; then
  echo "tla2tools.jar checksum mismatch: $got" >&2
  exit 2
fi

rm -rf "$OUT"
mkdir -p "$OUT"

echo "TLC HidePointer  MaxHidden=4 MaxHideCount=4 RecoverShows=4"
"$JAVA" -XX:+UseParallelGC -jar "$JAR" \
  -config "$ROOT/HidePointer.cfg" \
  -metadir "$OUT" \
  -workers 1 \
  "$ROOT/HidePointer.tla"
