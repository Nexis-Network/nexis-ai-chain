#!/bin/bash

function rm_expect {
  rm -rf /tmp/rmbak
  mkdir /tmp/rmbak
  TARGET="$1"
  shift
  pushd "$TARGET"
  cp -r "$@" /tmp/rmbak
  popd
  rm -rf "$TARGET"
  mkdir -p "$TARGET"
  mv /tmp/rmbak/* "$TARGET"
  rm -rf /tmp/rmbak
}

# blockchain
rm_expect ./nexis-blockchain/node/target/release nexis-node

# phost
rm_expect ./nexis-blockchain/phost/target/release phost

# pRuntime
rm -rf ./nexis-blockchain/pruntime/enclave/target
rm -rf ./nexis-blockchain/pruntime/app/target

# Cargo
rm /root/rustup-init && rm -rf /root/.cargo/registry && rm -rf /root/.cargo/git

# APT
rm -rf /var/lib/apt/lists/*
