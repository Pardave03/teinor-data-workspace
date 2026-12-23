#!/usr/bin/env bash
set -euo pipefail

export PATH="$HOME/.cargo/bin:$PATH"

if ! command -v rustup >/dev/null 2>&1; then
  echo "==> Installing Rust toolchain..."
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain stable
  export PATH="$HOME/.cargo/bin:$PATH"
fi

echo "==> Ensuring wasm32-unknown-unknown target..."
rustup target add wasm32-unknown-unknown

if ! command -v trunk >/dev/null 2>&1; then
  echo "==> Installing prebuilt Trunk binary..."
  mkdir -p "$HOME/.cargo/bin"
  if ! curl -fsSL "https://github.com/trunk-rs/trunk/releases/latest/download/trunk-x86_64-unknown-linux-gnu.tar.gz" \
      | tar -xzf - -C "$HOME/.cargo/bin"; then
    echo "==> Fallback: compiling Trunk via cargo..."
    cargo install --locked trunk
  fi
fi

echo "==> Building TEINOR frontend (TEINOR_API_BASE=${TEINOR_API_BASE:-<local default>})..."
trunk build --release
