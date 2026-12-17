# syntax=docker/dockerfile:1
# Multi-stage build. Rust crates are cached with BuildKit cache mounts: registry/git mount ids
# are SHARED with the other Rust projects on this host, the target mount is per-project, and
# the binaries are copied out of the target mount because a cache mount is not persisted into
# the image layer.
#
# Both chip types (Phase 15, 2026-11-05 - the laptop kit runs on Apple M-series and Intel/AMD
# Windows laptops): build stages run on the BUILD platform and Rust cross-compiles for the TARGET
# one; the final stages only COPY files, so `docker build --platform linux/amd64` works on this
# ARM64 host without emulation (rootless Docker cannot register QEMU). Native builds are unchanged
# in behaviour - the same stages simply run with build platform = target platform.

FROM --platform=$BUILDPLATFORM node:24.21.0-trixie AS frontend
WORKDIR /src/frontend
COPY frontend/package.json frontend/package-lock.json ./
RUN --mount=type=cache,id=npm-cache,target=/root/.npm npm ci
COPY frontend/ ./
RUN npm run build

FROM --platform=$BUILDPLATFORM rust:1.99.0-trixie AS backend
ARG TARGETARCH
WORKDIR /src/backend
# Target triple and, when it differs from the build machine, the cross C toolchain (for `ring`).
RUN case "$TARGETARCH" in amd64) t=x86_64 ;; arm64) t=aarch64 ;; *) echo "unsupported $TARGETARCH"; exit 1 ;; esac \
    && echo "$t-unknown-linux-gnu" > /tmp/triple \
    && if [ "$t" != "$(uname -m)" ]; then \
         apt-get update && apt-get install -y --no-install-recommends "gcc-$(echo $t | tr _ -)-linux-gnu" "libc6-dev-$TARGETARCH-cross" \
         && rm -rf /var/lib/apt/lists/*; \
       fi \
    && rustup target add "$t-unknown-linux-gnu"
ENV CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER=x86_64-linux-gnu-gcc \
    CC_x86_64_unknown_linux_gnu=x86_64-linux-gnu-gcc \
    CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc \
    CC_aarch64_unknown_linux_gnu=aarch64-linux-gnu-gcc
COPY backend/ ./
# On a native build the cross linker variables point at a compiler that is not installed, so the
# native triple uses the default toolchain (the variable for the native triple is cleared).
RUN --mount=type=cache,id=cargo-registry,target=/usr/local/cargo/registry \
    --mount=type=cache,id=cargo-git,target=/usr/local/cargo/git \
    --mount=type=cache,id=planer-target,target=/src/backend/target \
    T=$(cat /tmp/triple) \
    && if [ "${T%%-*}" = "$(uname -m)" ]; then \
         unset CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER CC_x86_64_unknown_linux_gnu \
               CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER CC_aarch64_unknown_linux_gnu; \
       fi \
    && cargo build --release --locked --target "$T" -p portal -p portalctl -p gateway \
    && cp "target/$T/release/portal" "target/$T/release/portalctl" "target/$T/release/gateway" /usr/local/bin/

# Data files for the runtime image, prepared on the build platform (they are the same for every
# chip): CA certificates for HTTPS (gateway -> LLM providers, portal -> gateway), time zones,
# DejaVu fonts (full Polish diacritics) for PDF exports and the unprivileged `app` user.
FROM --platform=$BUILDPLATFORM debian:trixie-20261005-slim AS runtime-files
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates tzdata fonts-dejavu-core \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --uid 10001 --no-create-home --shell /usr/sbin/nologin app

FROM debian:trixie-20261005-slim AS base
COPY --from=runtime-files /etc/passwd /etc/group /etc/
COPY --from=runtime-files /etc/ssl/certs /etc/ssl/certs
COPY --from=runtime-files /usr/share/ca-certificates /usr/share/ca-certificates
COPY --from=runtime-files /usr/share/zoneinfo /usr/share/zoneinfo
ENV TZ=Europe/Warsaw

# LLM gateway - runs on our EU host only; holds provider keys and prompts.
FROM base AS gateway
COPY --from=backend /usr/local/bin/gateway /usr/local/bin/
USER app
ENV PORT=5192
EXPOSE 5192
HEALTHCHECK --interval=30s --timeout=3s --retries=3 CMD ["gateway", "healthcheck"]
CMD ["gateway"]

# Portal - installed at schools or hosted by us. Last stage = default build target.
FROM base AS portal
# DejaVu fonts (full Polish diacritics) for PDF exports - Debian package, no downloads.
COPY --from=runtime-files /usr/share/fonts/truetype/dejavu /usr/share/fonts/truetype/dejavu
COPY --from=backend /usr/local/bin/portal /usr/local/bin/portalctl /usr/local/bin/
COPY --from=frontend /src/frontend/build /app/static
USER app
ENV STATIC_DIR=/app/static PORT=5190 FONT_DIR=/usr/share/fonts/truetype/dejavu
EXPOSE 5190
HEALTHCHECK --interval=30s --timeout=3s --retries=3 CMD ["portal", "healthcheck"]
CMD ["portal"]
