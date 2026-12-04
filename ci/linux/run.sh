#!/usr/bin/env bash
# Roda um comando no Linux sem GPU (lavapipe), em /src = esta worktree.
# Uso: ci/linux/run.sh cargo build -p sync_labs_ui_rune --example vitrine --locked
# OUT=<pasta do host> vai para /out (UI_CHECK_REPORT_DIR); ao fim imprime memory.peak do cgroup.
# Git Bash: pela fila, MSYS_NO_PATHCONV=1 tem de valer ANTES do sync_gate (o export abaixo chega tarde):
#   MSYS_NO_PATHCONV=1 sync_gate run -- bash ci/linux/run.sh /target/debug/examples/vitrine ...
set -euo pipefail
[ $# -gt 0 ] || { echo "uso: $0 <comando...>" >&2; exit 2; }

export MSYS_NO_PATHCONV=1 # Git Bash: nao reescrever /src, /out, /target
host_path() { if command -v cygpath >/dev/null; then cygpath -m "$1"; else printf '%s' "$1"; fi; }

repo=$(cd "$(dirname "$0")/../.." && pwd)
out=${OUT:-${TEMP:-/tmp}/trabalho/sync_labs_ui/$(date +%F)-linux}
mkdir -p "$out"

docker build -q -t sync_labs_ui-linux "$(host_path "$repo/ci/linux")" >/dev/null

docker run --rm \
  -v "$(host_path "$repo"):/src" \
  -v "$(host_path "$out"):/out" \
  -v sync_labs_ui-linux-target:/target \
  -v sync_labs_ui-linux-registry:/root/.cargo/registry \
  -v sync_labs_ui-linux-git:/root/.cargo/git \
  -w /src \
  -e CARGO_TARGET_DIR=/target \
  -e UI_CHECK_REPORT_DIR=/out \
  -e VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json \
  -e RUNE_SYSTEM_FONTS=off \
  -e CARGO_BUILD_JOBS=1 \
  sync_labs_ui-linux \
  sh -c '"$@"; rc=$?; echo "memory.peak=$(cat /sys/fs/cgroup/memory.peak 2>/dev/null || echo n/a)"; exit $rc' sh "$@"
