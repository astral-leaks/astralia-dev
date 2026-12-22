#!/bin/zsh
export PATH="$HOME/.cargo/bin:/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin:$PATH"
if ! command -v brew >/dev/null && [[ -x /usr/libexec/path_helper ]]; then
  eval "$(/usr/libexec/path_helper -s)"
fi
cd -- "${0:A:h}" || exit 1
if [[ "$1" == --standalone || ( ! -f local/client-runtime.json && ( $# == 0 || "$1" == --server-only ) ) ]]; then
  exec >/dev/null 2>&1
  set -e
  umask 077
  if [[ ! -e config/local.json ]]; then
    (set -C; cat config/config.json > config/local.json)
  fi
  if [[ -x bin/server ]]; then
    exec bin/server --config config/local.json
  fi
  cd server
  exec cargo run --quiet --locked --features astralia-infra/vendored-crypto --bin astralia-server -- --config ../config/local.json
fi
export ASTRALIA_LAYOUT="$PWD/commands/astralia.paths"
if [[ -z "$HOMEBREW_PREFIX" ]] && command -v brew >/dev/null; then
  export HOMEBREW_PREFIX="$(brew --prefix)"
  export PATH="$HOMEBREW_PREFIX/bin:$PATH"
fi

if [[ "$1" != --prune-target && "$1" != --warm-wine && "$1" != --build-server && "$1" != --build-launcher && -f local/official-swap.json ]]; then
  ./commands/Astralia-official-start.command --recover || exit $?
fi

case "$1" in
  --prune-target|--warm-wine|--check|--server-only|--build-server|--build-launcher|--mark-bags-read) ;;
  *)
    if [[ -f local/runtime/mizuki/pending-deployment.json ]]; then
      ./commands/Astralia-update.command --build mizuki-update -- --resume || exit $?
    fi ;;
esac

launcher_source="commands/src/launcher.rs"
launcher_manifest="commands/src/Cargo.toml"
launcher_binary="target/host-tools/astralia-staging-start"
network_binary="target/host-tools/astralia-wine-startup-network.dylib"
mkdir -p local/runtime target/host-tools target/logs || exit 1

if [[ ! -x "$launcher_binary" || "$launcher_source" -nt "$launcher_binary" || "$launcher_manifest" -nt "$launcher_binary" || commands/src/Cargo.lock -nt "$launcher_binary" ]]; then
  cargo build --manifest-path "$launcher_manifest" --release --bin astralia-staging-start --target-dir target >/dev/null 2>&1 || exit $?
  cp -f target/release/astralia-staging-start "$launcher_binary" && chmod 755 "$launcher_binary" || exit $?
fi

case "$1" in
  --prune-target|--warm-wine|--check|--server-only|--build-server|--build-launcher|--mark-bags-read) ;;
  *)
    if [[ ! -s "$network_binary" || "$launcher_source" -nt "$network_binary" ]]; then
      temp_lib=$(mktemp "${network_binary}.XXXXXX") || exit 1
      if rustc --edition 2024 -O --crate-type cdylib --cfg wine_startup_network "$launcher_source" -o "$temp_lib" >/dev/null 2>&1 && chmod 755 "$temp_lib" && mv -f -- "$temp_lib" "$network_binary"; then
        :
      else
        /usr/bin/unlink "$temp_lib" 2>/dev/null
        exit 1
      fi
    fi
    ;;
esac

[[ "$1" == --build-launcher ]] && exit 0

case "$1" in
  --prune-target|--warm-wine|--check|--server-only|--build-server) ;;
  *)
    bag_source="update/bag.cpp"
    bag_binary="target/host-tools/astralia-bag-read-prefs.exe"
    if [[ ! -x "$bag_binary" || "$bag_source" -nt "$bag_binary" ]]; then
      temp_bag=$(mktemp "${bag_binary}.XXXXXX") || exit 1
      if x86_64-w64-mingw32-g++ -std=c++20 -O2 -static -municode ${HOMEBREW_PREFIX:+-idirafter "$HOMEBREW_PREFIX/include"} "$bag_source" -o "$temp_bag" >/dev/null 2>&1 && chmod 755 "$temp_bag" && mv -f -- "$temp_bag" "$bag_binary"; then
        :
      else
        /usr/bin/unlink "$temp_bag" 2>/dev/null
        exit 1
      fi
    fi
    ;;
esac

"./$launcher_binary" "$PWD" "$@"
exit $?
