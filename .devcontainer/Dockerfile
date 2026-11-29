FROM mcr.microsoft.com/devcontainers/rust:2-1-trixie

RUN rustup target add wasm32-unknown-unknown

RUN apt-get update \
    && apt-get install -y --no-install-recommends chromium chromium-driver \
    && rm -rf /var/lib/apt/lists/*

RUN cargo install --root /usr/local wasm-bindgen-cli --version 0.2.130 --locked
