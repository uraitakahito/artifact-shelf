#!/usr/bin/env bash
# release に付ける CLI の binary に、入ってよい物だけが入っているかを見る。1 つでも違えば exit 1（release に付けない）。
#   1. 形: macOS の arm64 の実行 file・動く macOS の下限が 11.0・署名（ad-hoc）がある（ci/macho-info.pl で読む）
#   2. つながる library: ci/cli-libs.txt と同じ（OS の物だけ）
#   3. バージョン: 同じ source から作った host の binary の --version が Cargo.toml のバージョンと同じで、macOS の binary にもそのバージョンの字がある
#      （macOS の binary は Linux の runner では動かないので、--version は host の binary で打つ）
#   4. 秘密の走査: binary の中の字（ci/scan-binary.sh。image の binary と同じ決まり）。
#      source の走査は ci/check-image.sh がする（同じ commit に、CI の image と release の check で必ず流れる）
# 使い方: ci/check-cli.sh <macOS の binary> <host の binary>（CI の job `cli` と release の `check-cli` が流す）
set -euo pipefail

binary=${1:?使い方: ci/check-cli.sh <macOS の binary> <host の binary>}
host=${2:?使い方: ci/check-cli.sh <macOS の binary> <host の binary>}
here=$(cd "$(dirname "$0")" && pwd)

fail=0
ng() {
  echo "NG: $*" >&2
  fail=1
}
say() {
  echo "$*"
  if [ -n "${GITHUB_STEP_SUMMARY:-}" ]; then echo "$*" >>"$GITHUB_STEP_SUMMARY"; fi
}

say "### CLI の binary"
say '```'
say "$(wc -c <"$binary" | tr -d ' ') bytes"
# --- 1. 形 ---
info=$(perl "$here/macho-info.pl" "$binary")
say "$info"
say '```'
kind=$(printf '%s\n' "$info" | sed -n 's/^kind: //p')
[ "$kind" = "Mach-O 64-bit executable arm64" ] || ng "macOS の arm64 の実行 file でない: $kind"
minos=$(printf '%s\n' "$info" | sed -n 's/^minos: //p')
[ "$minos" = "11.0" ] || ng "動く macOS の下限が 11.0 でない: ${minos:-無い}"
sign=$(printf '%s\n' "$info" | sed -n 's/^codesign: //p')
[ "$sign" = "yes" ] || ng "署名が無い（arm64 の macOS は、署名の無い binary を動かさない）"

# --- 2. つながる library ---
libs=$(printf '%s\n' "$info" | sed -n 's/^dylib: //p' | LC_ALL=C sort)
[ "$libs" = "$(grep -v -E '^(#|$)' "$here/cli-libs.txt" | LC_ALL=C sort)" ] || ng "つながる library が ci/cli-libs.txt と違う"

# --- 3. バージョン ---
version=$(sed -n 's/^version = "\(.*\)"$/\1/p' "$here/../Cargo.toml" | head -1)
want="artifact-shelf $version"
got=$("$host" --version)
[ "$got" = "$want" ] || ng "--version が「${got}」（Cargo.toml のバージョンなら「${want}」）"
LC_ALL=C grep -a -q -F "$version" "$binary" || ng "macOS の binary に、バージョンの字「${version}」が無い"

# --- 4. 秘密の走査 ---
"$here/scan-binary.sh" "$binary" || ng "binary の走査に落ちた"

if [ "$fail" -ne 0 ]; then
  echo "CLI の確かめに落ちた。この binary は出さない。" >&2
  exit 1
fi
say "CLI の確かめ: 通った（${got}）"
