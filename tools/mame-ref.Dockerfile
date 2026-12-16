# Minimal headless MAME 0.289 reference container for deterministic cabemu Tier 2 QA.
# Pinned to upstream MAME tag mame0289 (commit f34f02505e32c1993c6a782b6814232cbfc74e36).
#
# Build:
#   docker build -f tools/mame-ref.Dockerfile -t cabemu-mame-ref:0.289 tools/
# Run via mame_audit.py:
#   python3 tools/mame_audit.py deep --mame-docker cabemu-mame-ref:0.289 \
#       --strict-mame-version --rom-dir /path/to/roms --out /tmp/deep tmnt2

FROM debian:bookworm-slim AS builder

ARG MAME_COMMIT=f34f02505e32c1993c6a782b6814232cbfc74e36
ARG BUILD_JOBS=4

RUN apt-get update && apt-get install -y --no-install-recommends \
    build-essential \
    ca-certificates \
    git \
    libfontconfig1-dev \
    libsdl2-dev \
    libsdl2-ttf-dev \
    pkg-config \
    python3 \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /src
RUN git init mame \
    && git -C mame remote add origin https://github.com/mamedev/mame.git \
    && git -C mame fetch --depth 1 origin "${MAME_COMMIT}" \
    && git -C mame checkout FETCH_HEAD

WORKDIR /src/mame
RUN make -j"${BUILD_JOBS}" \
    SUBTARGET=arcade \
    NOWERROR=1 \
    NO_OPENGL=1 \
    NO_BGFX=1 \
    NO_USE_MIDI=1 \
    NO_USE_PORTAUDIO=1 \
    NO_USE_PULSEAUDIO=1 \
    NO_USE_PIPEWIRE=1 \
    USE_QTDEBUG=0 \
    REGENIE=1 \
    && strip mamearcade

FROM debian:bookworm-slim AS runtime

RUN apt-get update && apt-get install -y --no-install-recommends \
    libfontconfig1 \
    libsdl2-2.0-0 \
    libsdl2-ttf-2.0-0 \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /src/mame/mamearcade /usr/local/bin/mame
RUN chmod 0755 /usr/local/bin/mame && /usr/local/bin/mame -version

WORKDIR /work
ENTRYPOINT []
CMD ["mame", "-version"]
