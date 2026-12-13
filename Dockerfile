FROM rust:1.100-slim-trixie AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY src/ src/
COPY examples/template.tape examples/
COPY skills/k7/SKILL.md skills/k7/
RUN cargo build --locked --release --bin k7

FROM debian:trixie-slim
RUN apt-get update && apt-get install -y --no-install-recommends \
        bash ffmpeg fonts-dejavu-core fonts-noto-color-emoji fonts-firacode fonts-jetbrains-mono \
    && rm -rf /var/lib/apt/lists/*
COPY --from=build /src/target/release/k7 /usr/local/bin/k7
ENV HOME=/tmp
WORKDIR /work
USER 1000:1000
ENTRYPOINT ["k7"]
CMD ["--help"]
