#!/bin/zsh
export PATH="/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin:$PATH"
if ! command -v brew >/dev/null && [[ -x /usr/libexec/path_helper ]]; then
  eval "$(/usr/libexec/path_helper -s)"
fi
export PATH="${CARGO_HOME:-$HOME/.cargo}/bin:$PATH"
cd -- "${0:A:h}" || exit 1
if [[ "$1" == --setup || "$1" == --standalone || ( ! -f unique/client-runtime.json && ( ( $# == 0 && -z "$ASTRALIA_GAME_DIR" ) || "$1" == --server-only ) ) ]]; then
  set -e
  umask 077
  settings=config/config.json
  [[ ! -f config/local.json ]] || settings=config/local.json
  [[ ! -f unique/local.json ]] || settings=unique/local.json
  mode=--config
  [[ "$1" != --setup ]] || mode=--setup
  cd server
  exec cargo run --locked --features astralia-infra/vendored-crypto --bin astralia-server -- "$mode" "../$settings"
fi
export ASTRALIA_LAYOUT="$PWD/commands/astralia.paths"
if [[ -z "$HOMEBREW_PREFIX" ]] && command -v brew >/dev/null; then
  export HOMEBREW_PREFIX="$(brew --prefix)"
fi
[[ -z "$HOMEBREW_PREFIX" ]] || export PATH="${CARGO_HOME:-$HOME/.cargo}/bin:$HOMEBREW_PREFIX/bin:$PATH"

if [[ "$1" != --check* && "$1" != --prune-target && "$1" != --warm-wine && "$1" != --build-server && "$1" != --build-launcher && -f unique/official-swap.json ]]; then
  ./commands/Astralia-official-start.command --recover || exit $?
fi

case "$1" in
  --prune-target|--warm-wine|--check|--check-server|--server-only|--build-server|--build-launcher|--mark-bags-read) ;;
  *)
    if [[ -f unique/mizuki/pending-deployment.json ]]; then
      ./commands/Astralia-update.command --build mizuki-update -- --resume || exit $?
    fi ;;
esac

launcher_source="commands/src/launcher.rs"
launcher_manifest="commands/src/Cargo.toml"
launcher_binary="target/host-tools/astralia-staging-start"
network_binary="target/host-tools/astralia-wine-startup-network.dylib"
mkdir -p target/host-tools target/logs || exit 1

for source in "$launcher_source" "$launcher_manifest" commands/src/{Cargo.lock,build.rs,startup.cpp,astralia_build.hpp} server/astralia-server/src/settings.rs server/astralia-combat/src/generated.rs; do
  if [[ ! -x "$launcher_binary" || "$source" -nt "$launcher_binary" ]]; then
    cargo build --locked --manifest-path "$launcher_manifest" --release --bin astralia-staging-start --target-dir target || exit $?
    cp -f target/release/astralia-staging-start "$launcher_binary" && chmod 755 "$launcher_binary" || exit $?
    break
  fi
done

case "$1" in
  --prune-target|--warm-wine|--check|--check-server|--server-only|--build-server|--build-launcher|--mark-bags-read) ;;
  *)
    if [[ ! -s "$network_binary" || "$launcher_source" -nt "$network_binary" ]] || ! lipo -verify_arch x86_64 "$network_binary" >/dev/null 2>&1; then
      temp_lib=$(mktemp "${network_binary}.XXXXXX") || exit 1
      if rustc --target x86_64-apple-darwin --edition 2024 -O --crate-type cdylib --cfg wine_startup_network "$launcher_source" -o "$temp_lib" && chmod 755 "$temp_lib" && mv -f -- "$temp_lib" "$network_binary"; then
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
  --prune-target|--warm-wine|--check|--check-server|--server-only|--build-server) ;;
  *)
    bag_source="update/bag.cpp"
    bag_binary="target/host-tools/astralia-bag-read-prefs.exe"
    if [[ ! -x "$bag_binary" || "$bag_source" -nt "$bag_binary" ]]; then
      temp_bag=$(mktemp "${bag_binary}.XXXXXX") || exit 1
      bag_include=()
      [[ -n "$HOMEBREW_PREFIX" ]] && bag_include=(-idirafter "$HOMEBREW_PREFIX/include")
      if x86_64-w64-mingw32-g++ -std=c++20 -O2 -static -municode "${bag_include[@]}" "$bag_source" -o "$temp_bag" && chmod 755 "$temp_bag" && mv -f -- "$temp_bag" "$bag_binary"; then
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
