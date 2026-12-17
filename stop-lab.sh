#!/bin/bash
set -eu
sbx exec algorithm-lab bash -ec '
pid=$(cat /run/algorithm-lab/pid)
readlink /proc/"$pid"/fd/* | grep -Fx /run/algorithm-lab/lock >/dev/null
test "$(cat /proc/$pid/comm)" = algorithm-lab
kill -TERM "$pid"
'
