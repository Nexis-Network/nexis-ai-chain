#!/bin/sh
set -e

cargo llvm-cov \
    --html \
    -p pink \
    -p pink-extension-runtime \
    -p pink-extension-macro \
    -p pink-extension \
    -p pink-capi \
    -p pink-types \
    -p pink-macro \
    -p nexis-git-revision \
    -p nexis-serde-more \
    -p nexis-crypto \
    -p nexis-mq \
    -p nexis-sanitized-logger \
    -p nexis-types \
    -p nexis-wasm-checker \
    -p reqwest-env-proxy \

