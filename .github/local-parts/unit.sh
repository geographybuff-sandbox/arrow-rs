#!/bin/bash
# arrow-json unit tests on main (with only the new test added) and on the branch, with and without the real feature
set -u
here=$(cd "$(dirname "$0")" && pwd); bad=0
check() { # side feature-label expected-passed expected-failed-tests...
  local side=$1 label=$2 passed=$3; shift 3
  local args=(); [ "$label" = arbitrary_precision ] && args=(--features serde_json/arbitrary_precision)
  local log=/tmp/unit-$side-$label.log rc=0
  (cd /tmp/tree && cargo test -p arrow-json --lib "${args[@]}") > "$log" 2>&1 || rc=$?
  grep -E '^test .*(FAILED|arbitrary_precision)|^test result|^error' "$log"
  local got want
  got=$(grep -oE '^test reader::tests::[a-z0-9_]+ \.\.\. FAILED' "$log" | sed -E 's/.*tests::([a-z0-9_]+) .*/\1/' | sort | tr '\n' ' ')
  want=$(printf '%s\n' "$@" | sort | sed '/^$/d' | tr '\n' ' ')
  local v=OK; [ "$got" = "$want" ] && grep -q "$passed passed; $# failed" "$log" || { v=DIFFERENT; bad=1; tail -40 "$log"; }
  echo "RESULT $side, $label: exit code $rc, $(grep '^test result' "$log" | cut -d. -f2 | cut -d';' -f1,2), expected $passed passed, $# failed: $v"
}
bash "$here/side.sh" main
git -C /tmp/tree checkout -q "$BRANCH" -- arrow-json/src/reader/mod.rs
echo "added to main (tests only):"; git -C /tmp/tree diff --cached | grep -E '^[-+]' 
check main default 230 test_serialize_arbitrary_precision_number
check main arbitrary_precision 224 test_serialize_arbitrary_precision_number test_coercing_primitive_into_string_decoder \
  test_fixed_size_list_ignore_type_conflicts test_float16_single_rounding test_serialize_decimal test_serialize_timestamp test_type_conflict_nulls
bash "$here/side.sh" branch
check branch default 231
check branch arbitrary_precision 229 test_float16_single_rounding test_type_conflict_nulls
exit $bad
