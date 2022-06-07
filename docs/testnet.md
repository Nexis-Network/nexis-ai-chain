Test net
====

### Prepare

- `mkdir ~/nexis`
- `mkdir ~/nexis/gk`
- `mkdir ~/nexis/pruntime_1`

### Build

- `git pull`
- `git submodule update --init`
- `cargo build --release`
- `cd standalone/pruntime/gramine-build && make dist PREFIX=../bin`

### Install

- `cp Workspaces/nexis-blockchain/target/release/nexis-node ~/nexis`

- `cp Workspaces/nexis-blockchain/target/release/pherry ~/nexis`
