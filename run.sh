#!/usr/bin/env bash
# Build if the UI or Rust sources changed, then launch KnowledgeRecaller.
# Artifacts go to /mnt/storage/cargo-target/KnowledgeRecaller (see .cargo/config.toml).
set -euo pipefail
cd "$(dirname "$0")"
cargo build --bin knowledge-recaller
exec /mnt/storage/cargo-target/KnowledgeRecaller/debug/knowledge-recaller "$@"
