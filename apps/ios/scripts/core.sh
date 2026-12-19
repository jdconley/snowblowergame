#!/bin/bash
# Builds the Rust game core for whatever Xcode is building for. Run by the app's first build phase.
set -euo pipefail
export PATH="$HOME/.cargo/bin:/opt/homebrew/bin:$PATH"
triple="${CORE_TRIPLE:-aarch64-apple-ios-sim}"
cd "$(dirname "$0")/../../.."
command -v cargo >/dev/null || { echo "error: Rust isn't installed (https://rustup.rs)"; exit 1; }
rustup target list --installed | grep -qx "$triple" || rustup target add "$triple"
# Xcode's SDKROOT would send Rust's own build-time programs looking for macOS in the iOS SDK.
env -u SDKROOT cargo build --release --target "$triple" -p snowblower-client
