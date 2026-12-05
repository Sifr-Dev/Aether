#!/bin/sh
# Runs every model in this repository. The dup-id run is expected to fail.
set -e
JAR=${TLA_JAR:-tla2tools.jar}
java -cp "$JAR" tlc2.TLC -cleanup -config AetherCrdtMerge.cfg AetherCrdtMerge.tla
java -cp "$JAR" tlc2.TLC -cleanup -config AetherCrdtMerge-large.cfg AetherCrdtMerge.tla
if java -cp "$JAR" tlc2.TLC -cleanup -config AetherCrdtMerge-dup-id.cfg AetherCrdtMerge.tla; then
    echo "unexpected: dup-id run should report a TotalOrder violation"
    exit 1
else
    echo "expected: dup-id run reported a TotalOrder violation"
fi
