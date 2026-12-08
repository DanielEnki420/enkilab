#!/usr/bin/env bash
# Production receives credentials from its environment. Fixtures receive only
# numeric loopback ports and use a disposable token.
set -eu -o pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
case "${1:-}" in
  production)
    [[ $# == 3 && ${KUMA_BASE:-} == https://* && -n ${CC_TOKEN_ENKILAB:-} ]] || { echo "Missing HTTPS production monitoring configuration" >&2; exit 2; }
    probe=(production "$2")
    binary=$3
    ;;
  fixture)
    [[ $# == 6 && $3 =~ ^[0-9]+$ && $4 =~ ^[0-9]+$ && $5 == fixture* ]] || exit 2
    probe=(fixture "$2" "$3")
    KUMA_BASE="http://127.0.0.1:$4/api/push"
    CC_TOKEN_ENKILAB=$5
    binary=$6
    ;;
  *) exit 2 ;;
esac
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
(umask 077; printf 'KUMA_BASE=%q\nCC_TOKEN_ENKILAB=%q\n' "$KUMA_BASE" "$CC_TOKEN_ENKILAB" > "$work/config")
# Upstream owns the EXIT trap in this child shell.
(
  set +e
  unset KUMA_BASE CC_TOKEN_ENKILAB
  export CC_CONFIG="$work/config"
  . "$root/vendor/correctness-checks/lib/common.sh" || exit 2
  cc_init CC_TOKEN_ENKILAB
  result=$(cc_run 50 "$binary" "${probe[@]}" 2>&1)
  rc=$?
  cc_finish_helper "$rc" "$result"
)
