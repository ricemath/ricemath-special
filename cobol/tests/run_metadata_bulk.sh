#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
mkdir -p target/langs/cobol
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-special-capi
cobc -x -free -Wall -Werror -fstatic-call -I cobol/copy \
  -o target/langs/cobol/metadata_bulk cobol/tests/metadata_bulk.cob \
  target/release/libricemath_special_capi.a -lpthread -ldl -lm
target/langs/cobol/metadata_bulk tests/data
