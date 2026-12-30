FROM rust:1.88-bookworm AS build
RUN rustup target add i686-unknown-linux-gnu
WORKDIR /src
COPY kernel.rs layout.ld ./
RUN rustc --edition 2021 --target i686-unknown-linux-gnu --emit=obj -C opt-level=2 -C panic=abort -C relocation-model=static kernel.rs -o kernel.o && ld -m elf_i386 -T layout.ld -o /kernel.elf kernel.o
FROM python:3.12-slim
RUN sed -i s,http://deb.debian.org,https://deb.debian.org,g /etc/apt/sources.list.d/debian.sources && apt-get -o Acquire::Retries=2 -o Acquire::https::Timeout=20 update && apt-get -o Acquire::Retries=2 -o Acquire::https::Timeout=20 install -y --no-install-recommends qemu-system-x86 && rm -rf /var/lib/apt/lists/*
COPY --from=build /kernel.elf /kernel.elf
COPY console.py /console.py
USER 10001
ENTRYPOINT ["python3","/console.py"]
