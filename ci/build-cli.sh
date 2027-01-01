#!/usr/bin/env bash
# release に付ける CLI（artifact-shelf。macOS・arm64）を作る。CI の job `cli` と release の workflow の `check-cli` が、同じこの script を使う。
#   ci/build-cli.sh          macOS の arm64 の binary を作る: target/aarch64-apple-darwin/release/artifact-shelf
#   ci/build-cli.sh --host   打った機械の OS・CPU の binary を作る: target/release/artifact-shelf
#                            （バージョンを --version で見て、CLI の試験で打つ物。macOS の binary は Linux では動かないため）
#
# macOS の binary も Linux の runner で作る（GitHub の macOS の runner は取り合いで、付かずに止まることがあるので使わない）。
# 結ぶのは zig（cargo-zigbuild が呼ぶ）。道具は ci/cli-cross-tools.txt のバージョンと sha256 で入れ、PATH に cargo-zigbuild と
# python3 -m ziglang が要る。target の std は `rustup target add aarch64-apple-darwin` で入れる。
# 動く macOS の下限は 11.0（Apple silicon の初めのバージョン。Rust の既定と同じ）。
#
# Rust は、source の path を binary に埋め込む（panic の文など）。そのままだと、build した人の home の path
# （runner なら /home/runner、手元なら自分の名）が外に出る。home と repo の path を、決まった名に付け替える。
# 付け替えが漏れたら、ci/check-cli.sh の走査が home の形で落とす。
# build に秘密は要らない。環境変数で値を渡さず、--locked で lock のとおりに作る。
set -euo pipefail
cd "$(dirname "$0")/.."

export RUSTFLAGS="--remap-path-prefix=$HOME=/h --remap-path-prefix=$PWD=/src"
# 出す CLI は crates/cli（package artifact-shelf・binary artifact-shelf）。
if [ "${1:-}" = "--host" ]; then
  cargo build --release --locked -p artifact-shelf
  echo "作った: target/release/artifact-shelf"
else
  export MACOSX_DEPLOYMENT_TARGET=11.0
  cargo zigbuild --release --locked -p artifact-shelf --target aarch64-apple-darwin
  echo "作った: target/aarch64-apple-darwin/release/artifact-shelf"
fi
