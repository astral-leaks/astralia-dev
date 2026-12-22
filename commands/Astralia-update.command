#!/usr/bin/env bash
set -e
[[ $# -gt 0 && -n "$1" ]] || exit 1
origin="$PWD"
export PATH="${CARGO_HOME:-$HOME/.cargo}/bin:$PATH"
if ! command -v brew >/dev/null && [[ -x /usr/libexec/path_helper ]]; then
  eval "$(/usr/libexec/path_helper -s)"
fi
cd -- "$(dirname -- "$0")/.." || exit 1
export ASTRALIA_LAYOUT="$PWD/commands/astralia.paths"
if [[ -z "${HOMEBREW_PREFIX:-}" ]] && command -v brew >/dev/null; then
  export HOMEBREW_PREFIX="$(brew --prefix)"
fi
if [[ -n "${HOMEBREW_PREFIX:-}" ]]; then
  export PATH="$HOMEBREW_PREFIX/bin:$PATH"
fi
case "$1" in
  --keep-db|--with-db|--compile-only)
    set -eu
    exec >/dev/null 2>&1
    select_packages() {
      local prefix="$1" packages
      packages="$prefix/opt/openssl@3/lib/pkgconfig:$prefix/lib/pkgconfig:$prefix/share/pkgconfig:${PKG_CONFIG_PATH:-}"
      PATH="$prefix/bin:$PATH" PKG_CONFIG_PATH="$packages" pkg-config --exists libcrypto nlohmann_json || return 1
      export HOMEBREW_PREFIX="$prefix" PKG_CONFIG_PATH="$packages" PATH="$prefix/bin:$PATH"
    }
    if [[ -z "${HOMEBREW_PREFIX:-}" ]] || ! select_packages "$HOMEBREW_PREFIX"; then
      while IFS= read -r tool; do
        prefix=$("$tool" --prefix) || continue
        select_packages "$prefix" && break
      done < <(type -aP brew)
    fi
    pkg-config --exists libcrypto nlohmann_json
    mkdir -p target/distribution
    tmp=$(mktemp target/distribution/.build-XXXXXXXX)
    trap 'unlink "$tmp" 2>/dev/null || true' EXIT
    c++ -std=c++20 -pthread $(pkg-config --cflags libcrypto nlohmann_json) share/src/build.cpp $(pkg-config --libs libcrypto) -lsqlite3 -o "$tmp"
    chmod 700 "$tmp"
    mv -f "$tmp" target/distribution/build
    trap - EXIT
    if [[ "$1" == --compile-only || "${2:-}" == --compile-only || "${2:-}" == --help ]]; then exit 0; fi
    exec ./target/distribution/build "$@"
    ;;
esac
source_file=commands/src/astralia_build.cpp
binary="$PWD/target/host-tools/astralia-tools"
mkdir -p target/host-tools
if [[ ! -x "$binary" || "$source_file" -nt "$binary" || commands/src/astralia_build.hpp -nt "$binary" ]]; then
  tmp=$(mktemp "$binary.XXXXXXXX")
  trap 'rm -f "$tmp"' EXIT
  "${CXX:-c++}" -std=c++20 -O2 ${HOMEBREW_PREFIX:+-I"$HOMEBREW_PREFIX/include"} "$source_file" -o "$tmp" 2>/dev/null
  chmod 755 "$tmp"
  mv -f "$tmp" "$binary"
  trap - EXIT
fi
if [[ "$1" == --build ]]; then
  exec "$binary" "$@"
fi
export ASTRALIA_UPDATE_BUILD_COMMAND="$binary"
"$binary" --prepare-update "$@" >/dev/null 2>&1
update="$PWD/target/update/bin/astralia-update"
root="$PWD"
cd -- "$origin"
exec "$update" "$root" "$@"
