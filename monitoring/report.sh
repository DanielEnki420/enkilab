#!/usr/bin/env bash
# Production receives credentials from its environment. Fixtures receive only
# numeric loopback ports and use a disposable token.
set -eu -o pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
mode=${1:-}
check_status=
case "$mode" in
  production)
    [[ $# == 3 ]] || exit 2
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
  notify)
    [[ $# == 2 ]] || exit 2
    check_status=$2
    ;;
  fixture-notify)
    [[ $# == 4 && $3 =~ ^[0-9]+$ && $4 == fixture* ]] || exit 2
    check_status=$2
    KUMA_BASE="http://127.0.0.1:$3/api/push"
    CC_TOKEN_ENKILAB=$4
    ;;
  *) exit 2 ;;
esac
if [[ $mode == production || $mode == notify ]]; then
  if ! [[ ${KUMA_BASE:-} =~ ^https://[^[:space:]]+$ && -n ${CC_TOKEN_ENKILAB:-} ]]; then
    echo "Missing HTTPS production monitoring configuration" >&2
    exit 2
  fi
fi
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
  if [[ $mode == notify || $mode == fixture-notify ]]; then
    case "$check_status" in
      success) cc_ok "Published EnkiLab check passed" ;;
      delivery-test) cc_ok "EnkiLab Kuma delivery test" ;;
      failure|cancelled|skipped) cc_fail "Published EnkiLab check: $check_status" ;;
      *) cc_fail "Published EnkiLab check returned an unexpected status" ;;
    esac
  fi
  result=$(cc_run 50 "$binary" "${probe[@]}" 2>&1)
  rc=$?
  cc_finish_helper "$rc" "$result"
)
