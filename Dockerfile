FROM ubuntu:18.04

ENV DEBIAN_FRONTEND=noninteractive

RUN apt update && apt install -y autoconf automake bison build-essential cmake curl dpkg-dev expect flex gcc-8 gdb git git-core gnupg kmod libboost-system-dev libboost-thread-dev libcurl4-openssl-dev libiptcdata0-dev libjsoncpp-dev liblog4cpp5-dev libprotobuf-c0-dev libprotobuf-dev libssl-dev libtool libxml2-dev ocaml ocamlbuild pkg-config protobuf-compiler python sudo systemd-sysv texinfo uuid-dev vim wget software-properties-common lsb-release apt-utils nginx

ADD ./dockerfile.d/01_llvm_10.sh /root
RUN bash /root/01_llvm_10.sh

ENV BINUTILS_PREFIX=/usr

ADD ./dockerfile.d/02_binutils.sh /root
RUN bash /root/02_binutils.sh

ADD ./dockerfile.d/03_sdk.sh /root
RUN bash /root/03_sdk.sh

# Sixth, PSW

ENV CODENAME        bionic
ENV VERSION         2.9.101.2-bionic1

ADD ./dockerfile.d/04_psw.sh /root
RUN bash /root/04_psw.sh

# Seventh, Rust

ENV rust_toolchain  nightly-2020-04-07
ADD ./dockerfile.d/05_rust.sh /root
RUN bash /root/05_rust.sh
ADD ./dockerfile.d/06_wasm.sh /root
RUN bash /root/06_wasm.sh

ENV DEBIAN_FRONTEND=''
ENV CODENAME=''
ENV VERSION=''

WORKDIR /root

# ====== download Nexis ======

# RUN git clone https://github.com/Nexis-Network/nexis-blockchain.git
# RUN cd nexis-blockclchain && git submodule update --init

# ====== download Nexis ======
RUN mkdir nexis-blockchain
ADD . nexis-blockchain

# ====== build nexis ======

RUN cd nexis-blockchain/node && PATH="$PATH:$HOME/.cargo/bin" bash ./scripts/console.sh wrap-build
RUN cd nexis-blockchain/phost && PATH="$PATH:$HOME/.cargo/bin" bash ./scripts/console.sh build --release
RUN cd nexis-blockchain/pruntime && PATH="$PATH:$HOME/.cargo/bin" SGX_SDK="/opt/sgxsdk" SGX_MODE=SW make

# ====== clean up ======

ADD dockerfile.d/cleanup.sh .
RUN bash cleanup.sh

# ====== start nexis ======
ADD dockerfile.d/startup.sh .
ADD dockerfile.d/api.nginx.conf /etc/nginx/sites-enabled/default
CMD bash ./startup.sh
