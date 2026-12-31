#!/bin/bash
# serde_json::Value rows with the real feature, nine column types; then the text decoder and a foreign struct with the same name
set -u
here=$(cd "$(dirname "$0")" && pwd); bad=0
for side in main branch; do
  bash "$here/side.sh" $side; o=/tmp/probe-$side.txt
  (cd "$here/probe" && cargo run -q --release --locked --features ap > $o) || bad=1; cat $o
  if [ $side = main ]; then
    n=$(grep -c 'ERR .*\$serde_json::private::Number' $o); [ "$n" = 9 ] && [ "$(wc -l < $o)" = 9 ] || bad=1
    echo "RESULT main, nine column types: $n of 9 fail with the error of the issue"
  else
    diff "$here/expected_probe.txt" $o && echo "RESULT branch, nine column types: 9 of 9 have the expected value" || { echo "RESULT branch: DIFFERENT"; bad=1; }
  fi
  (cd "$here/probe" && cargo run -q --release --locked --features ap -- other) || bad=1
  echo "-- the same without the feature"; (cd "$here/probe" && cargo run -q --release --locked -- other) || bad=1
  (cd "$here/bench" && cargo run -q --release --locked --example text | tee /tmp/text-$side.txt) || bad=1
done
diff <(grep '^text' /tmp/text-main.txt) <(grep '^text' /tmp/text-branch.txt) && echo "RESULT text decoder: main and branch give the same results" || bad=1
exit $bad
