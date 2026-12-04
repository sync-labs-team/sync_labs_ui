# Linux sem GPU para a vitrine e o juiz: Vulkan por lavapipe (CPU). Uso: ci/linux/run.sh.
# Base fixada por digest (a de 28/11/2026); apt e rustup "stable" seguem flutuando, versões no laudo da F0.
FROM ubuntu:24.04@sha256:562111b88caa79c71391c0c4d3c2114a7d5c35915c20561fd893cb1e07929e6b

RUN apt-get update \
 && DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends \
      build-essential pkg-config curl ca-certificates git \
      libxkbcommon-dev libwayland-dev mesa-vulkan-drivers \
 && rm -rf /var/lib/apt/lists/*

# Falha o build da imagem se o carregador Vulkan ou o ICD do lavapipe faltarem.
RUN ldconfig -p | grep -q libvulkan.so.1 && test -f /usr/share/vulkan/icd.d/lvp_icd.json

# rust-toolchain.toml pede stable com rustfmt, clippy e wasm32; na imagem, para nao baixar a cada run.
ENV PATH=/root/.cargo/bin:$PATH
RUN curl -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain stable \
      --component rustfmt --component clippy --target wasm32-unknown-unknown \
 && rustc --version && cargo clippy --version
