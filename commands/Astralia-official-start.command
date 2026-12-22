#!/bin/zsh
set -eu
cd -- "${0:A:h:h}" || exit 1
if [[ -f local/runtime/mizuki/pending-deployment.json && "${1:-}" != --check && "${1:-}" != --recover && "${1:-}" != --help ]]; then
  ./commands/Astralia-update.command --build mizuki-update -- --resume
fi
./commands/Astralia-update.command --build official-start >/dev/null 2>&1 || exit $?
exec ./target/commands/astralia-official-start --root "$PWD" "$@"
