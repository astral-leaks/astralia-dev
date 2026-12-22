#!/bin/sh
exec >/dev/null 2>&1
set -eu
umask 077
cd "$(dirname "$0")/.."
if [ -x bin/keygen ]; then
    exec bin/keygen init --output config/keys
fi
export PATH="$HOME/.cargo/bin:$PATH"
cd server
exec cargo run --quiet --locked --features astralia-infra/vendored-crypto --bin astralia-keygen -- init --output ../config/keys
