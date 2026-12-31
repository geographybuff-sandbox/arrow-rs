#!/bin/bash
# side.sh main|branch|no-inline : puts that commit in /tmp/tree and prints its hash
set -eu
case $1 in main) c=$BASE;; *) c=$BRANCH;; esac
git -C /tmp/tree checkout -q --force --detach "$c"
[ "$(git -C /tmp/tree rev-parse HEAD)" = "$c" ]
if [ "$1" = no-inline ]; then sed -i '/^    #\[inline\]$/d' /tmp/tree/arrow-json/src/reader/serializer.rs; fi
find /tmp/tree/arrow-json/src -name '*.rs' -exec touch {} +
echo "/tmp/tree is $1: $(git -C /tmp/tree rev-parse HEAD)$(git -C /tmp/tree diff --stat | tail -1)"
