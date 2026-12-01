#!/usr/bin/env bash
set -u

root="$(cd "$(dirname "$0")/../.." && pwd)"
script="$root/scripts/compare-fixtures"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
failures=0

setup() {
  rm -rf "$work/fixtures" "$work/samples"
  mkdir -p "$work/fixtures" "$work/samples"
  printf '{"version":"v0","salary":5000,"budgets":[]}' > "$work/samples/app-state-valid.json"
  printf '{"sample":"app-state-valid.json","state":{"version":"v0","salary":5000.0,"budgets":[]},"expected":{}}' > "$work/fixtures/app-state-valid.json"
}

expect() {
  local name="$1" want="$2" pattern="$3"
  local output status
  output="$("$script" "$work/fixtures" "$work/samples" 2>&1)"
  status=$?
  if [ "$want" = pass ] && [ "$status" -ne 0 ]; then
    echo "FAIL $name: expected pass, got $status: $output"
    failures=$((failures + 1))
  elif [ "$want" = fail ] && [ "$status" -eq 0 ]; then
    echo "FAIL $name: expected failure: $output"
    failures=$((failures + 1))
  elif [ -n "$pattern" ] && ! grep -q -- "$pattern" <<<"$output"; then
    echo "FAIL $name: output lacks '$pattern': $output"
    failures=$((failures + 1))
  else
    echo "ok   $name"
  fi
}

setup
expect same pass ""

setup
printf '{"version":"v0","salary":5001,"budgets":[]}' > "$work/samples/app-state-valid.json"
expect changed-number fail "app-state-valid.json differs"

setup
printf '{"version":"v0","salary":1,"budgets":[]}' > "$work/samples/app-state-new.json"
expect sample-without-fixture fail "app-state-new.json has no fixture"

setup
rm "$work/samples/app-state-valid.json"
expect fixture-without-sample fail "app-state-valid.json is missing"

[ "$failures" -eq 0 ]
