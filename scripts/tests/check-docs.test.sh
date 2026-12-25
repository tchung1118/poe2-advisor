#!/bin/sh
# Tests for scripts/check-docs against fixture trees.
cd "$(dirname "$0")/.." || exit 1
fx=tests/docs-fixtures
fail=0

run() { # name, expected exit, expected output substring
  out=$(sh ./check-docs "$fx/$1" 2>&1); code=$?
  if [ "$code" -ne "$2" ]; then echo "FAIL $1: exit $code, want $2"; fail=1; return; fi
  if [ -n "$3" ] && ! printf '%s\n' "$out" | grep -qF "$3"; then
    echo "FAIL $1: output lacks '$3': $out"; fail=1; return
  fi
  echo "ok $1"
}

run good 0 ""
run bad-budget 1 "AGENTS.md: over budget"
run bad-noheader 1 "docs/x.md: no Budget header"
run bad-link 1 "docs/x.md: broken link missing.md"
run bad-brief 1 "docs/work/A.md: front matter missing status"
exit $fail
