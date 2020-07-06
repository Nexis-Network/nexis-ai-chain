#!/bin/bash

rm -rf /tmp/rmbak
mkdir /tmp/rmbak
cp ./nexis-blockchain/target/release/nexis-node /tmp/rmbak
cp ./nexis-blockchain/target/release/phost /tmp/rmbak
rm -rf ./nexis-blockchain/target/release
mv /tmp/rmbak ./nexis-blockchain/target/release

# pRuntime
rm -rf ./nexis-blockchain/pruntime/enclave/target
rm -rf ./nexis-blockchain/pruntime/app/target

# Cargo
rm /root/rustup-init && rm -rf /root/.cargo/registry && rm -rf /root/.cargo/git

# APT
rm -rf /var/lib/apt/lists/*
