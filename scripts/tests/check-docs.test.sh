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

# briefs_complete: every work item has a brief with the exact depends_on list.
briefs_complete() {
  root=$(cd .. && pwd)
  for pair in 'A:[W0]' 'B:[W0]' 'C:[W0]' 'D:[W0]' 'E:[W0]' 'F1:[W0]' \
    'F2:[W0, F1]' 'F3:[W0, F1]' 'F4:[F3]' 'F5:[F3]' \
    'G:[F2, F3, F4, F5, C, D, E]' 'H0:[W0]' 'H:[G, F4, F5, H0, C]' 'J1:[W0]'; do
    id=${pair%%:*}; want=${pair#*:}
    f=$root/docs/work/$id.md
    if [ ! -f "$f" ]; then echo "FAIL briefs_complete: missing docs/work/$id.md"; fail=1; continue; fi
    got=$(sed -n 's/^depends_on: *//p' "$f" | head -n 1)
    if [ "$got" != "$want" ]; then
      echo "FAIL briefs_complete: $id depends_on '$got', want '$want'"; fail=1
    fi
  done
  [ "$fail" -eq 0 ] && echo "ok briefs_complete"
}
briefs_complete
exit $fail
