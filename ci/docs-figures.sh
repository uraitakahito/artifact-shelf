#!/usr/bin/env bash
# 本の DB のページ（Archify の explainer）を描く・描いた物が元より古くないかを見る。
#   元: docs/figures/<名>.archify.md（Archify の explainer の Markdown。今は db.ja と db.en）と、
#       その中の `@diagram … source=<file>` が読む ERD の JSON（db-erd.ja.json・db-erd.en.json）
#   描いた物: docs/figures/<名>.html（1 つの file で閉じたページ）。ci/docs-build.sh が、日本語を
#             docs/book/figures/db.html に、英語を docs/book/en/figures/db.html に置く。
# 使い方:
#   ARCHIFY=<Archify の archify/bin/archify.mjs の path> ci/docs-figures.sh   描き直す（node が要る。Archify のバージョンは下の ARCHIFY_VERSION）
#   ci/docs-figures.sh --check                                           描いた物が元と合うかを見るだけ（node も Archify も要らない。CI）
# 描く時は、HTML の 2 行目に注 `<!-- 元: <元の file> sha256:<hash> Archify <バージョン> -->` を書く。
# hash は、元の Markdown と、それが読む JSON を、この順に続けた中身の物。
# --check は、この注と元の今の中身から作った注を比べ、違えば（元を直して描き直していない）落ちる。
# 描き方は docs/src/development.md の「DB のページを描き直す」。
set -euo pipefail

ARCHIFY_VERSION=3.3.5
root=$(cd "$(dirname "$0")/.." && pwd)
dir=$root/docs/figures
check=false
if [ "${1:-}" = "--check" ]; then check=true; fi

shopt -s nullglob
sources=("$dir"/*.archify.md)
if [ "${#sources[@]}" -eq 0 ]; then
  echo "NG: docs/figures/ に元（*.archify.md）が無い" >&2
  exit 1
fi

if ! $check; then
  archify=${ARCHIFY:?ARCHIFY に Archify の archify/bin/archify.mjs の path を入れる}
  have=$(node -p 'require(process.argv[1]).version' "$(dirname "$archify")/../package.json")
  if [ "$have" != "$ARCHIFY_VERSION" ]; then
    echo "NG: Archify のバージョンが ${have}（$ARCHIFY_VERSION で描く。上げる時は、この file の ARCHIFY_VERSION を直して、描き直す）" >&2
    exit 1
  fi
fi

# macOS には sha256sum が無いので、shasum を使う（ci/gen.sh と同じ形）。
sha256() { if command -v sha256sum >/dev/null; then sha256sum | cut -d' ' -f1; else shasum -a 256 | cut -d' ' -f1; fi; }

status=0
for src in "${sources[@]}"; do
  name=$(basename "$src" .archify.md)
  # Markdown が読む JSON（`@diagram … source=<file>`。同じ folder の file）。
  deps=()
  while IFS= read -r dep; do
    [ -s "$dir/$dep" ] || { echo "NG: docs/figures/$name.archify.md が読む docs/figures/$dep が無い" >&2; exit 1; }
    deps+=("$dep")
  done < <(sed -n 's/^@diagram .* source=\([^ ]*\).*/\1/p' "$src")
  files="docs/figures/$name.archify.md"
  for dep in ${deps[@]+"${deps[@]}"}; do files="$files + $dep"; done
  hash=$(cd "$dir" && cat "$name.archify.md" ${deps[@]+"${deps[@]}"} | sha256)
  note="<!-- 元: $files sha256:$hash Archify $ARCHIFY_VERSION -->"
  out=$dir/$name.html
  if $check; then
    if [ ! -s "$out" ]; then
      echo "NG: docs/figures/$name.html が無い（ci/docs-figures.sh で描く）" >&2
      status=1
    elif [ "$(sed -n 2p "$out")" != "$note" ]; then
      echo "NG: docs/figures/$name.html が、元（${files}）の今の中身から描いた物でない（ci/docs-figures.sh で描き直して、元と一緒に commit する）" >&2
      status=1
    fi
  else
    # 描いた物は、元の file を「出した file からの相対の path」で覚える。だから同じ folder に描く。
    tmp=$dir/.$name.tmp.html
    node "$archify" render explainer "$src" "$tmp" --quality showcase --repo-root "$root" >/dev/null 2>&1 || {
      rm -f "$tmp"
      echo "NG: docs/figures/$name.archify.md を描けない（node \"\$ARCHIFY\" validate explainer docs/figures/$name.archify.md で誤りを見る）" >&2
      exit 1
    }
    # 1 行目（<!doctype html>）の次に注を入れる。
    { sed -n 1p "$tmp"; echo "$note"; sed '1d' "$tmp"; } > "$out"
    rm "$tmp"
    echo "描いた: docs/figures/$name.html"
  fi
done

if $check && [ "$status" = 0 ]; then
  echo "OK: DB のページは元と合う（元 ${#sources[@]} つ）"
fi
exit "$status"
