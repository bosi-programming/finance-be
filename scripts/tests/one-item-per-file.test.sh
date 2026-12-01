#!/usr/bin/env bash
set -u

root="$(cd "$(dirname "$0")/../.." && pwd)"
script="$root/scripts/one-item-per-file"
fixtures="$root/scripts/tests/fixtures"
failures=0

expect() {
  local name="$1" want="$2" pattern="$3"
  local output status
  output="$("$script" "$fixtures/$name" 2>&1)"
  status=$?
  if [ "$want" = pass ] && [ "$status" -ne 0 ]; then
    echo "FAIL $name: expected pass, got $status: $output"
    failures=$((failures + 1))
  elif [ "$want" = fail ] && [ "$status" -eq 0 ]; then
    echo "FAIL $name: expected failure"
    failures=$((failures + 1))
  elif [ -n "$pattern" ] && ! grep -q -- "$pattern" <<<"$output"; then
    echo "FAIL $name: output lacks '$pattern': $output"
    failures=$((failures + 1))
  else
    echo "ok   $name"
  fi
}

expect ok pass ""
expect two-items fail "two-items/src/thing.rs: 2 public items"
expect inline-tests fail "inline-tests/src/thing.rs: inline mod tests"
expect lib-item fail "lib-item/src/lib.rs: 1 public items"

[ "$failures" -eq 0 ]
