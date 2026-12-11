#!/usr/bin/env bash
# Puts stand-ins for cargo, rustc and rustup first on the PATH that fail
# loudly, so an app build that reaches for Rust fails instead of compiling.
set -euo pipefail
dir="$RUNNER_TEMP/without-rust"
mkdir -p "$dir"
for tool in cargo rustc rustup; do
  printf '#!/bin/sh\necho "%s was called, but apps must build without Rust" >&2\nexit 1\n' "$tool" > "$dir/$tool"
  chmod +x "$dir/$tool"
done
echo "$dir" >> "$GITHUB_PATH"
