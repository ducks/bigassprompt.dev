#!/bin/sh
set -eu
bap=$1
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
cp -R examples/bean-ledger/. "$tmp/"
cd "$tmp"
mv BIGASSPROMPT.md expected
"$bap" list
"$bap" validate
"$bap" build --stdout > preview
cmp expected preview
"$bap" build
cmp preview BIGASSPROMPT.md
echo '$ bap build --check'
"$bap" build --check
echo 'Run all tests before reporting a change.' > skills/foundation/SKILL.md
echo '$ bap build --check'
code=0
"$bap" build --check || code=$?
echo "exit $code"
test "$code" = 3
cmp preview BIGASSPROMPT.md
echo '$ bap build'
"$bap" build
"$bap" build --check
"$bap" build --stdout > preview
cmp preview BIGASSPROMPT.md
diff -u expected BIGASSPROMPT.md || test "$?" = 1
