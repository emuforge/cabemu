#!/usr/bin/env python3
"""Two-tier agentic audio/video QA and closed-box MAME reference diff tool for cabemu.

Subcommands:
  smoke       Fast Tier 1 family sweep via cabemu-dev probe (no MAME required).
  deep        Deep Tier 2 closed-box /usr/games/mame vs cabemu-dev WAV + screenshot diff.
  self-test   Run pure-Python DSP, image codec, and symptom detector unit tests.

Zero external pip dependencies: uses Python 3 standard library only.
"""

from __future__ import annotations

import argparse
import concurrent.futures
import json
import math
import os
from pathlib import Path
import re
import shutil
import struct
import subprocess
import sys
import tempfile
import unittest
import wave
import zlib


EXPECTED_MAME_VERSION = "0.289"


def parse_mame_version(raw: str) -> str:
    """Extract numeric MAME version token (e.g. '0.289') from `mame -version` output."""
    m = re.search(r"\b(\d+\.\d+)\b", raw)
    return m.group(1) if m else raw.strip()


def detect_cabemu_commit() -> str:
    repo_root = Path(__file__).resolve().parent.parent
    try:
        proc = subprocess.run(
            ["git", "-C", str(repo_root), "rev-parse", "--short", "HEAD"],
            capture_output=True,
            text=True,
            timeout=5,
        )
        if proc.returncode == 0 and proc.stdout.strip():
            return proc.stdout.strip()
    except OSError:
        pass
    return "unknown"


def probe_mame_version(
    mame_bin: Path, mame_docker: str | None
) -> tuple[str, str]:
    """Run `<mame> -version` via local binary or Docker image. Returns (runner, version)."""
    if mame_docker:
        cmd = ["docker", "run", "--rm", "--network=none", mame_docker, "mame", "-version"]
        runner = "docker"
    else:
        cmd = [str(mame_bin), "-version"]
        runner = "local"
    proc = subprocess.run(cmd, capture_output=True, text=True)
    if proc.returncode != 0:
        raise RuntimeError(
            f"failed to query MAME version via {' '.join(cmd)}: {proc.stderr.strip()}"
        )
    out = proc.stdout.strip() or proc.stderr.strip()
    return runner, parse_mame_version(out)


# ---------------------------------------------------------------------------
# Pure-Python image I/O (PPM P6, 8-bit PNG decode/encode) and visual diffing
# ---------------------------------------------------------------------------


def read_ppm(path: Path) -> tuple[int, int, bytes]:
    """Read a binary P6 PPM image into (width, height, rgb_bytes)."""
    data = path.read_bytes()
    if not data.startswith(b"P6"):
        raise ValueError(f"{path}: expected P6 PPM header")
    idx = 2
    tokens: list[bytes] = []
    n = len(data)
    while len(tokens) < 3 and idx < n:
        while idx < n and data[idx] in b" \t\r\n":
            idx += 1
        if idx < n and data[idx] == ord("#"):
            while idx < n and data[idx] != ord("\n"):
                idx += 1
            continue
        start = idx
        while idx < n and data[idx] not in b" \t\r\n#":
            idx += 1
        if idx > start:
            tokens.append(data[start:idx])
    if len(tokens) < 3:
        raise ValueError(f"{path}: truncated PPM header")
    w = int(tokens[0])
    h = int(tokens[1])
    maxval = int(tokens[2])
    if maxval != 255:
        raise ValueError(f"{path}: unsupported PPM maxval {maxval}")
    # Single whitespace separator before raw RGB payload
    idx += 1
    expected = w * h * 3
    rgb = data[idx : idx + expected]
    if len(rgb) != expected:
        raise ValueError(f"{path}: expected {expected} RGB bytes, got {len(rgb)}")
    return w, h, rgb


def _png_chunk(tag: bytes, payload: bytes) -> bytes:
    crc = zlib.crc32(tag)
    crc = zlib.crc32(payload, crc) & 0xFFFFFFFF
    return struct.pack(">I", len(payload)) + tag + payload + struct.pack(">I", crc)


def write_png(path: Path, width: int, height: int, rgb: bytes) -> None:
    """Encode 24-bit RGB bytes to a standard non-interlaced PNG file."""
    stride = width * 3
    if len(rgb) != stride * height:
        raise ValueError(f"RGB buffer size {len(rgb)} != {stride * height}")
    raw = bytearray()
    for y in range(height):
        raw.append(0)  # Filter type 0 (None)
        row_start = y * stride
        raw.extend(rgb[row_start : row_start + stride])
    ihdr = struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0)
    idat = zlib.compress(bytes(raw), level=6)
    png = (
        b"\x89PNG\r\n\x1a\n"
        + _png_chunk(b"IHDR", ihdr)
        + _png_chunk(b"IDAT", idat)
        + _png_chunk(b"IEND", b"")
    )
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(png)


def _paeth(a: int, b: int, c: int) -> int:
    p = a + b - c
    pa = abs(p - a)
    pb = abs(p - b)
    pc = abs(p - c)
    if pa <= pb and pa <= pc:
        return a
    if pb <= pc:
        return b
    return c


def read_png(path: Path) -> tuple[int, int, bytes]:
    """Decode an 8-bit non-interlaced PNG (gray, RGB, indexed, RGBA) to RGB bytes."""
    data = path.read_bytes()
    if data[:8] != b"\x89PNG\r\n\x1a\n":
        raise ValueError(f"{path}: invalid PNG signature")
    pos = 8
    width = height = bit_depth = color_type = interlace = 0
    palette = b""
    idat_parts: list[bytes] = []
    while pos + 8 <= len(data):
        length, ctype = struct.unpack(">I4s", data[pos : pos + 8])
        pos += 8
        payload = data[pos : pos + length]
        pos += length + 4  # skip CRC
        if ctype == b"IHDR":
            width, height, bit_depth, color_type, _comp, _filt, interlace = struct.unpack(
                ">IIBBBBB", payload
            )
        elif ctype == b"PLTE":
            palette = payload
        elif ctype == b"IDAT":
            idat_parts.append(payload)
        elif ctype == b"IEND":
            break
    if bit_depth != 8 or interlace != 0:
        raise ValueError(
            f"{path}: unsupported PNG bit_depth={bit_depth} interlace={interlace}"
        )
    bpp_map = {0: 1, 2: 3, 3: 1, 4: 2, 6: 4}
    if color_type not in bpp_map:
        raise ValueError(f"{path}: unsupported PNG color_type={color_type}")
    bpp = bpp_map[color_type]
    stride = width * bpp
    raw = zlib.decompress(b"".join(idat_parts))

    prev = bytearray(stride)
    rows: list[bytes] = []
    rpos = 0
    for _y in range(height):
        ftype = raw[rpos]
        rpos += 1
        src = raw[rpos : rpos + stride]
        rpos += stride
        cur = bytearray(stride)
        if ftype == 0:
            cur[:] = src
        elif ftype == 1:
            for i in range(stride):
                left = cur[i - bpp] if i >= bpp else 0
                cur[i] = (src[i] + left) & 0xFF
        elif ftype == 2:
            for i in range(stride):
                cur[i] = (src[i] + prev[i]) & 0xFF
        elif ftype == 3:
            for i in range(stride):
                left = cur[i - bpp] if i >= bpp else 0
                cur[i] = (src[i] + ((left + prev[i]) >> 1)) & 0xFF
        elif ftype == 4:
            for i in range(stride):
                left = cur[i - bpp] if i >= bpp else 0
                up = prev[i]
                up_left = prev[i - bpp] if i >= bpp else 0
                cur[i] = (src[i] + _paeth(left, up, up_left)) & 0xFF
        else:
            raise ValueError(f"{path}: unknown PNG filter {ftype}")
        rows.append(bytes(cur))
        prev = cur

    if color_type == 2:
        return width, height, b"".join(rows)
    out = bytearray(width * height * 3)
    di = 0
    for row in rows:
        if color_type == 6:
            for i in range(0, stride, 4):
                out[di] = row[i]
                out[di + 1] = row[i + 1]
                out[di + 2] = row[i + 2]
                di += 3
        elif color_type == 0:
            for v in row:
                out[di] = v
                out[di + 1] = v
                out[di + 2] = v
                di += 3
        elif color_type == 4:
            for i in range(0, stride, 2):
                v = row[i]
                out[di] = v
                out[di + 1] = v
                out[di + 2] = v
                di += 3
        elif color_type == 3:
            for idx in row:
                pi = idx * 3
                out[di] = palette[pi]
                out[di + 1] = palette[pi + 1]
                out[di + 2] = palette[pi + 2]
                di += 3
    return width, height, bytes(out)


def load_image(path: Path) -> tuple[int, int, bytes]:
    if path.suffix.lower() == ".ppm":
        return read_ppm(path)
    return read_png(path)


def resize_rgb_nearest(
    w: int, h: int, rgb: bytes, tw: int, th: int
) -> bytes:
    """Nearest-neighbor resize of RGB bytes to (tw, th)."""
    if w == tw and h == th:
        return rgb
    out = bytearray(tw * th * 3)
    x_map = [min(w - 1, (x * w) // tw) * 3 for x in range(tw)]
    di = 0
    for y in range(th):
        sy = min(h - 1, (y * h) // th)
        row_off = sy * w * 3
        for sx3 in x_map:
            si = row_off + sx3
            out[di] = rgb[si]
            out[di + 1] = rgb[si + 1]
            out[di + 2] = rgb[si + 2]
            di += 3
    return bytes(out)


def downsample_grid(
    w: int, h: int, rgb: bytes, gw: int = 96, gh: int = 72
) -> list[tuple[float, float, float]]:
    """Box-sample RGB image onto a gw x gh normalized float grid (0.0..1.0)."""
    grid: list[tuple[float, float, float]] = []
    stride = w * 3
    inv255 = 1.0 / 255.0
    for gy in range(gh):
        y0 = (gy * h) // gh
        y1 = max(y0 + 1, ((gy + 1) * h) // gh)
        for gx in range(gw):
            x0 = (gx * w) // gw
            x1 = max(x0 + 1, ((gx + 1) * w) // gw)
            rs = gs = bs = 0
            cnt = 0
            for y in range(y0, y1):
                base = y * stride
                for x in range(x0, x1):
                    p = base + x * 3
                    rs += rgb[p]
                    gs += rgb[p + 1]
                    bs += rgb[p + 2]
                    cnt += 1
            scale = inv255 / max(1, cnt)
            grid.append((rs * scale, gs * scale, bs * scale))
    return grid


def non_black_ratio(w: int, h: int, rgb: bytes) -> float:
    total = w * h
    if total == 0:
        return 0.0
    nb = 0
    for i in range(0, len(rgb), 3):
        if rgb[i] > 4 or rgb[i + 1] > 4 or rgb[i + 2] > 4:
            nb += 1
    return nb / total


def compare_images(
    cab_img: tuple[int, int, bytes],
    mame_img: tuple[int, int, bytes],
    gw: int = 96,
    gh: int = 72,
) -> dict:
    """Compute quantitative video diff metrics between cabemu and MAME frames."""
    cw, ch, crgb = cab_img
    mw, mh, mrgb = mame_img
    aspect_mismatch = (cw > ch) != (mw > mh) if (cw != ch and mw != mh) else False
    cab_nb = non_black_ratio(cw, ch, crgb)
    mame_nb = non_black_ratio(mw, mh, mrgb)

    cg = downsample_grid(cw, ch, crgb, gw, gh)
    mg = downsample_grid(mw, mh, mrgb, gw, gh)
    n = len(cg)

    mae_sum = 0.0
    rb_swap_sum = 0.0
    vflip_sum = 0.0
    bright_diffs = 0
    min_x, min_y, max_x, max_y = gw, gh, -1, -1

    bins = 8
    c_hist = [[0] * bins for _ in range(3)]
    m_hist = [[0] * bins for _ in range(3)]

    for idx in range(n):
        cr, cg_v, cb = cg[idx]
        mr, mg_v, mb = mg[idx]
        dr = abs(cr - mr)
        dg = abs(cg_v - mg_v)
        db = abs(cb - mb)
        cell_err = (dr + dg + db) / 3.0
        mae_sum += cell_err
        rb_swap_sum += (abs(cb - mr) + dg + abs(cr - mb)) / 3.0

        y = idx // gw
        x = idx % gw
        fy = gh - 1 - y
        fr, fg, fb = cg[fy * gw + x]
        vflip_sum += (abs(fr - mr) + abs(fg - mg_v) + abs(fb - mb)) / 3.0

        if cell_err > 0.15:
            bright_diffs += 1
            if x < min_x:
                min_x = x
            if x > max_x:
                max_x = x
            if y < min_y:
                min_y = y
            if y > max_y:
                max_y = y

        for ch_i, val in enumerate((cr, cg_v, cb)):
            c_hist[ch_i][min(bins - 1, int(val * bins))] += 1
        for ch_i, val in enumerate((mr, mg_v, mb)):
            m_hist[ch_i][min(bins - 1, int(val * bins))] += 1

    mae = mae_sum / max(1, n)
    rb_swap_mae = rb_swap_sum / max(1, n)
    vflip_mae = vflip_sum / max(1, n)
    bright_ratio = bright_diffs / max(1, n)

    hist_l1 = 0.0
    for ch_i in range(3):
        for b in range(bins):
            hist_l1 += abs(c_hist[ch_i][b] - m_hist[ch_i][b]) / max(1, n)
    hist_l1 /= 3.0

    bbox_norm = (
        [
            round(min_x / gw, 3),
            round(min_y / gh, 3),
            round((max_x + 1) / gw, 3),
            round((max_y + 1) / gh, 3),
        ]
        if max_x >= 0
        else None
    )

    return {
        "cab_size": [cw, ch],
        "mame_size": [mw, mh],
        "aspect_mismatch": aspect_mismatch,
        "cab_non_black": round(cab_nb, 4),
        "mame_non_black": round(mame_nb, 4),
        "mae": round(mae, 4),
        "bright_diff_ratio": round(bright_ratio, 4),
        "rgb_hist_l1": round(hist_l1, 4),
        "rb_swap_mae": round(rb_swap_mae, 4),
        "rb_swap_improves": mae > 0.08 and rb_swap_mae < mae * 0.65,
        "vflip_mae": round(vflip_mae, 4),
        "vflip_improves": mae > 0.08 and vflip_mae < mae * 0.65,
        "diff_bbox_norm": bbox_norm,
    }


def write_compare_png(
    cab_img: tuple[int, int, bytes],
    mame_img: tuple[int, int, bytes],
    out_path: Path,
    bbox_norm: list[float] | None = None,
) -> None:
    """Render a 3-panel [cabemu | MAME | diff-heatmap] PNG with diff bounding box."""
    cw, ch, crgb = cab_img
    mw, mh, mrgb = mame_img
    tw, th = mw, mh
    c_aligned = resize_rgb_nearest(cw, ch, crgb, tw, th)
    m_aligned = mrgb

    gap = 4
    out_w = tw * 3 + gap * 2
    out = bytearray(out_w * th * 3)

    # Fill gap strips with neutral gray
    for y in range(th):
        row_off = y * out_w * 3
        for gx in (tw, tw * 2 + gap):
            for dx in range(gap):
                p = row_off + (gx + dx) * 3
                out[p] = 48
                out[p + 1] = 48
                out[p + 2] = 48

    # Copy cabemu, MAME, and compute amplified diff heatmap
    for y in range(th):
        src_row = y * tw * 3
        dst_row = y * out_w * 3
        out[dst_row : dst_row + tw * 3] = c_aligned[src_row : src_row + tw * 3]
        m_dst = dst_row + (tw + gap) * 3
        out[m_dst : m_dst + tw * 3] = m_aligned[src_row : src_row + tw * 3]
        d_dst = dst_row + (tw * 2 + gap * 2) * 3
        for x in range(tw):
            si = src_row + x * 3
            dr = abs(c_aligned[si] - m_aligned[si])
            dg = abs(c_aligned[si + 1] - m_aligned[si + 1])
            db = abs(c_aligned[si + 2] - m_aligned[si + 2])
            mag = min(255, (dr + dg + db))
            di = d_dst + x * 3
            if mag < 24:
                out[di] = 0
                out[di + 1] = 0
                out[di + 2] = mag * 2
            elif mag < 128:
                out[di] = min(255, mag * 2)
                out[di + 1] = min(255, mag * 2)
                out[di + 2] = 0
            else:
                out[di] = 255
                out[di + 1] = max(0, 255 - (mag - 128) * 2)
                out[di + 2] = 0

    # Draw bright cyan bounding box around bright-diff region on heatmap panel
    if bbox_norm is not None:
        x0 = max(0, min(tw - 1, int(bbox_norm[0] * tw)))
        y0 = max(0, min(th - 1, int(bbox_norm[1] * th)))
        x1 = max(x0, min(tw - 1, int(bbox_norm[2] * tw) - 1))
        y1 = max(y0, min(th - 1, int(bbox_norm[3] * th) - 1))
        panel_x = tw * 2 + gap * 2
        for x in range(x0, x1 + 1):
            for y in (y0, y1):
                p = (y * out_w + panel_x + x) * 3
                out[p] = 0
                out[p + 1] = 255
                out[p + 2] = 255
        for y in range(y0, y1 + 1):
            for x in (x0, x1):
                p = (y * out_w + panel_x + x) * 3
                out[p] = 0
                out[p + 1] = 255
                out[p + 2] = 255

    write_png(out_path, out_w, th, bytes(out))


# ---------------------------------------------------------------------------
# Pure-Python Audio WAV I/O, FFT, Spectral/Envelope DSP, and Audio Diffing
# ---------------------------------------------------------------------------


def read_wav_stereo(path: Path):
    """Read 16-bit PCM WAV (mono or stereo) into (sample_rate, left, right) float arrays."""
    import numpy as np

    with wave.open(str(path), "rb") as wf:
        channels = wf.getnchannels()
        sampwidth = wf.getsampwidth()
        sr = wf.getframerate()
        raw = wf.readframes(wf.getnframes())
    if sampwidth != 2:
        raise ValueError(f"{path}: expected 16-bit PCM WAV, got {sampwidth * 8}-bit")
    data = np.frombuffer(raw, dtype="<i2").astype(np.float64)
    if channels == 1:
        return sr, data, data
    if channels == 2:
        n = len(data) // 2
        return sr, data[0 : 2 * n : 2], data[1 : 2 * n : 2]
    raise ValueError(f"{path}: unsupported channel count {channels}")


def write_wav_stereo(
    path: Path, sr: int, left: list[float], right: list[float]
) -> None:
    """Write 16-bit stereo PCM WAV (used in unit self-tests)."""
    n = min(len(left), len(right))
    interleaved = []
    for i in range(n):
        lv = max(-32768, min(32767, int(round(left[i]))))
        rv = max(-32768, min(32767, int(round(right[i]))))
        interleaved.append(lv)
        interleaved.append(rv)
    path.parent.mkdir(parents=True, exist_ok=True)
    with wave.open(str(path), "wb") as wf:
        wf.setnchannels(2)
        wf.setsampwidth(2)
        wf.setframerate(sr)
        wf.writeframes(struct.pack(f"<{len(interleaved)}h", *interleaved))


def phase_audio_metrics(sr: int, left, right) -> dict:
    """Compute DC offset, AC RMS, peak, clipping, L/R balance, and ZCR Hz."""
    import numpy as np

    left = np.asarray(left, dtype=np.float64)
    right = np.asarray(right, dtype=np.float64)
    n = min(len(left), len(right))
    if n == 0:
        return {"duration_s": 0.0, "peak": 0, "dc_offset": 0.0, "rms": 0.0, "ac_rms": 0.0,
                "clip_count": 0, "clip_ratio": 0.0, "lr_ratio": 1.0, "zcr_hz": 0.0}
    l, r = left[:n], right[:n]
    l_ac, r_ac = l.std(), r.std()
    dc = 0.5 * (l.mean() + r.mean())
    total = n * 2
    rms = math.sqrt(float((l * l).sum() + (r * r).sum()) / total)
    dl, dr = l - dc, r - dc
    ac_rms = math.sqrt(float((dl * dl).sum() + (dr * dr).sum()) / total)
    peak = float(max(np.abs(l).max(), np.abs(r).max()))
    clips = int((np.abs(l) >= 32760.0).sum() + (np.abs(r) >= 32760.0).sum())
    sign = np.sign(dl + dr)
    sign = sign[sign != 0]
    zcr = int((sign[1:] != sign[:-1]).sum())
    hi_lr = max(l_ac, r_ac)
    lr_ratio = 1.0 if hi_lr < 1e-6 else min(l_ac, r_ac) / hi_lr
    zcr_hz = (zcr * sr) / (2.0 * n) if n > 1 else 0.0
    return {
        "duration_s": round(n / max(1, sr), 3),
        "peak": int(round(peak)),
        "dc_offset": round(float(dc), 1),
        "rms": round(rms, 1),
        "ac_rms": round(ac_rms, 1),
        "clip_count": clips,
        "clip_ratio": round(clips / total, 4),
        "lr_ratio": round(float(lr_ratio), 4),
        "zcr_hz": round(zcr_hz, 1),
    }


def _frame_ac_rms(mono, win: int):
    """AC RMS of each whole window of `win` samples."""
    import numpy as np

    k = len(mono) // win
    if k == 0:
        return np.zeros(0)
    return mono[: k * win].reshape(k, win).std(axis=1)


def detect_onset_ms(sr: int, left, right, start_sec: float, idle_ac_rms: float) -> float | None:
    """Detect first 1/60s window after start_sec where AC audio exceeds noise floor."""
    import numpy as np

    start_idx = max(0, int(round(start_sec * sr)))
    win = max(64, int(round(sr / 60.0)))
    n = min(len(left), len(right))
    if start_idx >= n:
        return None
    thresh = max(30.0, idle_ac_rms * 2.5) if idle_ac_rms < 150.0 else 30.0
    mono = 0.5 * (np.asarray(left[start_idx:n]) + np.asarray(right[start_idx:n]))
    hits = np.flatnonzero(_frame_ac_rms(mono, win) > thresh)
    if hits.size == 0:
        return None
    return round((int(hits[0]) * win * 1000.0) / sr, 1)


OCTAVE_BANDS: list[tuple[str, float, float]] = [
    ("<125", 0.0, 125.0),
    ("125-250", 125.0, 250.0),
    ("250-500", 250.0, 500.0),
    ("500-1000", 500.0, 1000.0),
    ("1000-2000", 1000.0, 2000.0),
    ("2000-4000", 2000.0, 4000.0),
    ("4000-8000", 4000.0, 8000.0),
    (">8000", 8000.0, 1e9),
]


def spectral_and_envelope_metrics(sr: int, left, right, start_sec: float) -> dict:
    """Compute octave-band spectrum, spectral centroid Hz, HF ratio, and envelope tempo Hz."""
    import numpy as np

    empty = {"active_seconds": 0.0, "spectral_centroid_hz": 0.0, "hf_energy_ratio": 0.0,
             "envelope_tempo_hz": 0.0, "band_energy": {name: 0.0 for name, _, _ in OCTAVE_BANDS}}
    start_idx = max(0, int(round(start_sec * sr)))
    n = min(len(left), len(right))
    mono = 0.5 * (np.asarray(left[start_idx:n], dtype=np.float64) + np.asarray(right[start_idx:n], dtype=np.float64))
    if len(mono) < 1024:
        return empty
    frame_len = max(64, int(round(sr / 60.0)))
    env = _frame_ac_rms(mono, frame_len)
    offsets = np.arange(len(env)) * frame_len
    active_offsets = offsets[(env > 25.0) & (offsets + 1024 <= len(mono))]
    if active_offsets.size == 0:
        return empty
    active_seconds = active_offsets.size / 60.0

    fft_n = 1024
    half = fft_n // 2
    max_blocks = 24
    if active_offsets.size <= max_blocks:
        chosen = active_offsets
    else:
        step = active_offsets.size / max_blocks
        chosen = active_offsets[(np.arange(max_blocks) * step).astype(int)]
    hann = 0.5 * (1.0 - np.cos(2.0 * np.pi * np.arange(fft_n) / (fft_n - 1)))
    blocks = np.stack([mono[o : o + fft_n] for o in chosen])
    blocks = (blocks - blocks.mean(axis=1, keepdims=True)) * hann
    power = (np.abs(np.fft.fft(blocks, axis=1)[:, :half]) ** 2).sum(axis=0)
    power[0] = 0.0
    freqs = np.arange(half) * (sr / fft_n)
    total_p = float(power[1:].sum())
    if total_p <= 1e-12:
        centroid, hf_ratio = 0.0, 0.0
        bands = {name: 0.0 for name, _, _ in OCTAVE_BANDS}
    else:
        centroid = float((freqs[1:] * power[1:]).sum() / total_p)
        hf_ratio = float(power[1:][freqs[1:] >= 2000.0].sum() / total_p)
        bands = {
            name: round(float(power[1:][(freqs[1:] >= lo) & (freqs[1:] < hi)].sum() / total_p), 4)
            for name, lo, hi in OCTAVE_BANDS
        }

    env_active = env[env > 15.0]
    env_tempo_hz = 0.0
    if env_active.size >= 32:
        env_n = 1
        while env_n < env_active.size and env_n < 1024:
            env_n <<= 1
        seg = env_active[:env_n]
        w = 0.5 * (1.0 - np.cos(2.0 * np.pi * np.arange(seg.size) / max(1, seg.size - 1)))
        buf = np.zeros(env_n)
        buf[: seg.size] = (seg - seg.mean()) * w
        p = np.abs(np.fft.fft(buf)[: env_n // 2]) ** 2
        f = np.arange(env_n // 2) * (60.0 / env_n)
        sel = (np.arange(env_n // 2) >= 1) & (f >= 0.5) & (f <= 25.0)
        if p[sel].sum() > 1e-12:
            env_tempo_hz = float((f[sel] * p[sel]).sum() / p[sel].sum())

    return {
        "active_seconds": round(active_seconds, 2),
        "spectral_centroid_hz": round(centroid, 1),
        "hf_energy_ratio": round(hf_ratio, 4),
        "envelope_tempo_hz": round(env_tempo_hz, 2),
        "band_energy": bands,
    }


def _cosine_sim(a: dict[str, float], b: dict[str, float]) -> float:
    keys = [name for name, _, _ in OCTAVE_BANDS]
    dot = sum(a.get(k, 0.0) * b.get(k, 0.0) for k in keys)
    na = math.sqrt(sum(a.get(k, 0.0) ** 2 for k in keys))
    nb = math.sqrt(sum(b.get(k, 0.0) ** 2 for k in keys))
    if na < 1e-9 or nb < 1e-9:
        return 0.0
    return dot / (na * nb)


def compare_audio(
    cab_wav: Path, mame_wav: Path, attract_frames: int, fps: float = 60.0
) -> dict:
    """Compare cabemu WAV and MAME reference WAV across idle and ingame phases."""
    c_sr, c_l, c_r = read_wav_stereo(cab_wav)
    m_sr, m_l, m_r = read_wav_stereo(mame_wav)
    split_sec = attract_frames / fps

    c_split = min(len(c_l), int(round(split_sec * c_sr)))
    m_split = min(len(m_l), int(round(split_sec * m_sr)))

    c_idle = phase_audio_metrics(c_sr, c_l[:c_split], c_r[:c_split])
    c_ingame = phase_audio_metrics(c_sr, c_l[c_split:], c_r[c_split:])
    m_idle = phase_audio_metrics(m_sr, m_l[:m_split], m_r[:m_split])
    m_ingame = phase_audio_metrics(m_sr, m_l[m_split:], m_r[m_split:])

    c_onset = detect_onset_ms(c_sr, c_l, c_r, split_sec, c_idle["ac_rms"])
    m_onset = detect_onset_ms(m_sr, m_l, m_r, split_sec, m_idle["ac_rms"])
    onset_delta_ms = (
        round(c_onset - m_onset, 1)
        if (c_onset is not None and m_onset is not None)
        else None
    )

    c_spec = spectral_and_envelope_metrics(c_sr, c_l, c_r, split_sec)
    m_spec = spectral_and_envelope_metrics(m_sr, m_l, m_r, split_sec)

    def safe_ratio(a: float, b: float) -> float | None:
        if b <= 1e-6:
            return None
        return round(a / b, 3)

    return {
        "cabemu_sample_rate": c_sr,
        "mame_sample_rate": m_sr,
        "split_sec": round(split_sec, 2),
        "cabemu": {
            "idle": c_idle,
            "ingame": c_ingame,
            "onset_ms": c_onset,
            "spectral": c_spec,
        },
        "mame": {
            "idle": m_idle,
            "ingame": m_ingame,
            "onset_ms": m_onset,
            "spectral": m_spec,
        },
        "diff": {
            "ingame_ac_rms_ratio": safe_ratio(c_ingame["ac_rms"], m_ingame["ac_rms"]),
            "onset_delta_ms": onset_delta_ms,
            "centroid_ratio": safe_ratio(
                c_spec["spectral_centroid_hz"], m_spec["spectral_centroid_hz"]
            ),
            "zcr_ratio": safe_ratio(c_ingame["zcr_hz"], m_ingame["zcr_hz"]),
            "envelope_tempo_ratio": safe_ratio(
                c_spec["envelope_tempo_hz"], m_spec["envelope_tempo_hz"]
            ),
            "spectral_cosine_sim": round(
                _cosine_sim(c_spec["band_energy"], m_spec["band_energy"]), 4
            ),
        },
    }


def diagnose_symptoms(audio_cmp: dict, video_cmps: dict[str, dict]) -> list[str]:
    """Emit structured, agent-ready symptom strings from audio and video diff metrics."""
    symptoms: list[str] = []
    ca = audio_cmp["cabemu"]
    ma = audio_cmp["mame"]
    ad = audio_cmp["diff"]

    c_ig = ca["ingame"]
    m_ig = ma["ingame"]
    c_id = ca["idle"]
    m_id = ma["idle"]
    c_sp = ca["spectral"]
    m_sp = ma["spectral"]

    if c_ig["ac_rms"] < 5.0 and m_ig["ac_rms"] >= 40.0:
        symptoms.append(
            f"AUDIO_SILENT: cabemu ingame ac_rms={c_ig['ac_rms']} vs MAME {m_ig['ac_rms']}"
        )
    if abs(c_ig["dc_offset"]) > 2000.0 and abs(m_ig["dc_offset"]) < 1000.0:
        symptoms.append(
            f"AUDIO_DC_OFFSET: cabemu dc={c_ig['dc_offset']} vs MAME {m_ig['dc_offset']}"
        )
    if c_ig["clip_ratio"] > 0.01 and c_ig["clip_ratio"] > max(0.005, m_ig["clip_ratio"] * 3.0):
        symptoms.append(
            f"AUDIO_CLIPPING: cabemu clip_ratio={c_ig['clip_ratio']:.4f} vs MAME {m_ig['clip_ratio']:.4f}"
        )
    if c_id["ac_rms"] > 300.0 and m_id["ac_rms"] < 100.0:
        symptoms.append(
            f"AUDIO_IDLE_NOISE: cabemu idle ac_rms={c_id['ac_rms']} vs MAME {m_id['ac_rms']}"
        )
    if c_ig["ac_rms"] >= 50.0 and c_ig["lr_ratio"] < 0.05 and m_ig["lr_ratio"] > 0.30:
        symptoms.append(
            f"AUDIO_DEAD_CHANNEL: cabemu lr_ratio={c_ig['lr_ratio']} vs MAME {m_ig['lr_ratio']}"
        )
    if ad["onset_delta_ms"] is not None and ad["onset_delta_ms"] > 400.0:
        symptoms.append(
            f"AUDIO_DELAYED: cabemu onset +{ad['onset_delta_ms'] / 1000.0:.2f}s behind MAME "
            f"({ca['onset_ms']} ms vs {ma['onset_ms']} ms)"
        )
    if c_ig["ac_rms"] >= 40.0 and m_ig["ac_rms"] >= 40.0:
        cr = ad["centroid_ratio"]
        zr = ad["zcr_ratio"]
        tr = ad["envelope_tempo_ratio"]
        if cr is not None and cr < 0.55:
            symptoms.append(
                f"AUDIO_PITCH_SLOW: spectral centroid {cr:.2f}x of MAME "
                f"({c_sp['spectral_centroid_hz']} Hz vs {m_sp['spectral_centroid_hz']} Hz), "
                f"zcr={zr}x"
            )
        elif cr is not None and cr > 1.85:
            symptoms.append(
                f"AUDIO_PITCH_FAST: spectral centroid {cr:.2f}x of MAME "
                f"({c_sp['spectral_centroid_hz']} Hz vs {m_sp['spectral_centroid_hz']} Hz)"
            )
        if (
            tr is not None
            and c_sp["active_seconds"] >= 1.5
            and m_sp["active_seconds"] >= 1.5
            and tr < 0.55
        ):
            symptoms.append(
                f"AUDIO_TEMPO_SLOW: envelope modulation {tr:.2f}x of MAME "
                f"({c_sp['envelope_tempo_hz']} Hz vs {m_sp['envelope_tempo_hz']} Hz)"
            )
        elif (
            tr is not None
            and c_sp["active_seconds"] >= 1.5
            and m_sp["active_seconds"] >= 1.5
            and tr > 1.85
        ):
            symptoms.append(
                f"AUDIO_TEMPO_FAST: envelope modulation {tr:.2f}x of MAME "
                f"({c_sp['envelope_tempo_hz']} Hz vs {m_sp['envelope_tempo_hz']} Hz)"
            )
        rms_r = ad["ingame_ac_rms_ratio"]
        if rms_r is not None and rms_r < 0.20:
            symptoms.append(
                f"AUDIO_LEVEL_LOW: cabemu ingame ac_rms {rms_r:.2f}x of MAME "
                f"({c_ig['ac_rms']} vs {m_ig['ac_rms']})"
            )
        elif rms_r is not None and rms_r > 4.0:
            symptoms.append(
                f"AUDIO_LEVEL_HIGH: cabemu ingame ac_rms {rms_r:.2f}x of MAME "
                f"({c_ig['ac_rms']} vs {m_ig['ac_rms']})"
            )

    for label, vc in video_cmps.items():
        if vc["aspect_mismatch"]:
            symptoms.append(
                f"VIDEO_ORIENTATION_MISMATCH({label}): cabemu {vc['cab_size']} vs MAME {vc['mame_size']}"
            )
        if vc["vflip_improves"]:
            symptoms.append(
                f"VIDEO_UPSIDE_DOWN({label}): vertical flip lowers MAE {vc['mae']:.3f} -> {vc['vflip_mae']:.3f}"
            )
        if vc["rb_swap_improves"]:
            symptoms.append(
                f"VIDEO_COLOR_SWAP({label}): R/B swap lowers MAE {vc['mae']:.3f} -> {vc['rb_swap_mae']:.3f}"
            )
        if vc["cab_non_black"] < 0.02 and vc["mame_non_black"] > 0.10:
            symptoms.append(
                f"VIDEO_BLANK({label}): cabemu non_black={vc['cab_non_black']:.3f} vs MAME {vc['mame_non_black']:.3f}"
            )
        elif vc["mae"] > 0.16 or (vc["bright_diff_ratio"] > 0.30 and vc["mae"] > 0.12):
            tag = "VIDEO_GAMEPLAY_DIFF" if "gameplay" in label else "VIDEO_FRAME_DIFF"
            symptoms.append(
                f"{tag}({label}): MAE={vc['mae']:.3f} bright_diff={vc['bright_diff_ratio']:.2f} "
                f"hist_l1={vc['rgb_hist_l1']:.3f} bbox={vc['diff_bbox_norm']}"
            )

    return symptoms


# ---------------------------------------------------------------------------
# Schedule generation & MAME Lua driver
# ---------------------------------------------------------------------------


def build_deep_schedule(
    total_frames: int, fast_boot: bool, attract: int | None = None
) -> tuple[int, list[dict], list[tuple[str, int]]]:
    """Return (attract_frames, input_spans, labeled_checkpoints) shared by cabemu and MAME.

    `attract` overrides how many frames run untouched before the first coin."""
    if attract is None:
        attract = 240 if fast_boot else min(420, max(120, int(total_frames * 0.35)))
    spans: list[dict] = [
        # Wave 1: coin-up and initial start/confirm
        {"start": attract, "end": attract + 8, "buttons": ["coin"]},
        {"start": attract + 30, "end": attract + 38, "buttons": ["coin"]},
        {"start": attract + 60, "end": attract + 68, "buttons": ["start"]},
        {"start": attract + 90, "end": attract + 98, "buttons": ["btn1"]},
        # Wave 2: second start + confirm for games with post-coin title/character-select screens
        {"start": attract + 150, "end": attract + 158, "buttons": ["start"]},
        {"start": attract + 190, "end": attract + 198, "buttons": ["btn1"]},
        {"start": attract + 230, "end": attract + 238, "buttons": ["btn1"]},
    ]
    # Active gameplay movement + action bursts
    g_start = attract + 260
    dirs = ["right", "left", "up", "down"]
    step = 0
    f = g_start
    while f < total_frames:
        d = dirs[step % len(dirs)]
        d_end = min(total_frames, f + 30)
        spans.append({"start": f, "end": d_end, "buttons": [d]})
        if f + 6 < total_frames:
            spans.append({"start": f + 6, "end": min(total_frames, f + 14), "buttons": ["btn1"]})
        if f + 18 < total_frames:
            spans.append({"start": f + 18, "end": min(total_frames, f + 24), "buttons": ["btn2"]})
        f += 30
        step += 1

    last = max(1, total_frames - 1)
    checkpoints = [
        ("attract", min(last, max(10, attract - 10))),
        ("post_coin", min(last, attract + 210)),
        ("gameplay_1", min(last, attract + 480)),
        ("gameplay_2", min(last, max(attract + 600, last - 30))),
    ]
    # Ensure strictly increasing frame indices
    deduped: list[tuple[str, int]] = []
    seen: set[int] = set()
    for label, cf in checkpoints:
        while cf in seen and cf < last:
            cf += 1
        if cf not in seen:
            seen.add(cf)
            deduped.append((label, cf))
    return attract, spans, deduped


MAME_BUTTON_MAP = {
    "coin": "COIN1",
    "start": "START1",
    "up": "P1_JOYSTICK_UP",
    "down": "P1_JOYSTICK_DOWN",
    "left": "P1_JOYSTICK_LEFT",
    "right": "P1_JOYSTICK_RIGHT",
    "btn1": "P1_BUTTON1",
    "btn2": "P1_BUTTON2",
    "btn3": "P1_BUTTON3",
}


RAM_DUMP_LUA = """
-- Every RAM range of the main CPU (below 128 KiB each) after each frame, in
-- {root}/ram.bin, listed in {root}/ram.txt as "start end" in hex.
local ram_ranges = {{}}
local ram_out = nil
local ram_space = nil
local function dump_ram_open()
  if not ram_out then
    ram_space = manager.machine.devices[":maincpu"].spaces["program"]
    local list = io.open("{root}/ram.txt", "w")
    for _, e in ipairs(ram_space.map.entries) do
      if e.read and e.read.handlertype == "ram" and (e.address_end - e.address_start) < 0x20000 then
        table.insert(ram_ranges, {{ e.address_start, e.address_end }})
        list:write(string.format("%x %x\\n", e.address_start, e.address_end))
      end
    end
    list:close()
    ram_out = io.open("{root}/ram.bin", "wb")
  end
end
local function dump_ram_body()
  for _, r in ipairs(ram_ranges) do
    ram_out:write(ram_space:read_range(r[1], r[2], 8))
  end
end
local function dump_ram()
  dump_ram_open()
  dump_ram_body()
end

-- cabemu's frame ends after vertical blank, MAME's frame callback comes where it
-- starts; so RAM is read in a coroutine on MAME's own timer at the end of each
-- blank ("{point}"), where cabemu reads it.
local ram_screen = nil
for _, scr in pairs(manager.machine.screens) do ram_screen = scr break end
local function ram_sampler()
  local point = "{point}"
  if point:sub(1, 5) == "scan:" then
    -- Calibration: RAM every STEP scanlines, each record after a 2-byte line number.
    local step = tonumber(point:sub(6))
    local total_lines = math.floor(ram_screen.frame_period / ram_screen.scan_period + 0.5)
    local line = 0
    while true do
      local wait = ram_screen:time_until_pos(line)
      if wait > 0 then emu.wait(wait) end
      if not ram_out then dump_ram_open() end
      ram_out:write(string.pack("<I2", line))
      dump_ram_body()
      line = line + step
      if line >= total_lines then line = 0 end
    end
  end
  while true do
    local wait
    if point == "vblank_end" then
      wait = ram_screen:time_until_vblank_end()
    elseif point:sub(1, 5) == "line:" then
      wait = ram_screen:time_until_pos(tonumber(point:sub(6)))
      if wait <= 0 then wait = ram_screen.frame_period end
    else
      wait = ram_screen:time_until_vblank_start()
    end
    if type(wait) ~= "number" then wait = wait:as_double() end
    if wait <= 0 then
      emu.wait(ram_screen.frame_period / 2)
    else
      emu.wait(wait)
      dump_ram()
      emu.wait(ram_screen.frame_period / 4)
    end
  end
end
local ram_thread = nil
"""


def generate_mame_lua(
    total_frames: int, spans: list[dict], checkpoint_frames: list[int], ram_root: str | None = None,
    ram_point: str = "frame", frames_root: str | None = None,
) -> str:
    """Generate a MAME -autoboot_script Lua driver matching the exact cabemu schedule.

    With `ram_root`, the main CPU's RAM is also written after every frame."""
    span_lines = []
    for sp in spans:
        m_types = [MAME_BUTTON_MAP[b] for b in sp["buttons"] if b in MAME_BUTTON_MAP]
        if not m_types:
            continue
        btn_lua = ", ".join(f'"{t}"' for t in m_types)
        span_lines.append(
            f"  {{ s = {sp['start']}, e = {sp['end']}, b = {{ {btn_lua} }} }},"
        )
    cp_lua = ", ".join(f"[{f}] = true" for f in checkpoint_frames)
    if frames_root:
        # The screen's raw pixels (native orientation, 32-bit) after a frame/width/height header.
        # At the frame callback the bitmap holds the frame before's picture, so it is labelled so.
        shot = (
            "if not frames_out then frames_out = io.open('" + frames_root + "/frames.bin', 'wb') end "
            "local scr = nil; for _, s in pairs(manager.machine.screens) do scr = s break end "
            "local px, w, h = scr:pixels(); frames_out:write(string.pack('<I4I2I2', frame - 1, w, h)); "
            "frames_out:write(px); frames_out:flush()"
        )
    else:
        shot = "manager.machine.video:snapshot()"
    ram_lua = RAM_DUMP_LUA.format(root=ram_root, point=ram_point) if ram_root else ""
    if not ram_root:
        ram_call = ""
    elif ram_point == "frame":
        # MAME's frame callback comes as vertical blank starts, where a cabemu frame ends.
        ram_call = "dump_ram()"
    else:
        ram_call = "if not ram_thread then ram_thread = coroutine.create(ram_sampler); coroutine.resume(ram_thread) end"
    ram_close = "if ram_out then ram_out:close() end" if ram_root else ""
    return f"""-- Auto-generated by cabemu tools/mame_audit.py
local total_frames = {total_frames}
local checkpoints = {{ {cp_lua} }}
local spans = {{
{os.linesep.join(span_lines)}
}}

local tracked = {{
  "COIN1", "START1",
  "P1_JOYSTICK_UP", "P1_JOYSTICK_DOWN", "P1_JOYSTICK_LEFT", "P1_JOYSTICK_RIGHT",
  "P1_BUTTON1", "P1_BUTTON2", "P1_BUTTON3"
}}

local name_fallback = {{
  ["coin 1"] = "COIN1",
  ["1 player start"] = "START1",
  ["p1 up"] = "P1_JOYSTICK_UP",
  ["p1 down"] = "P1_JOYSTICK_DOWN",
  ["p1 left"] = "P1_JOYSTICK_LEFT",
  ["p1 right"] = "P1_JOYSTICK_RIGHT",
  ["p1 button 1"] = "P1_BUTTON1",
  ["p1 button 2"] = "P1_BUTTON2",
  ["p1 button 3"] = "P1_BUTTON3",
  ["p1 attack"] = "P1_BUTTON1",
  ["p1 jump"] = "P1_BUTTON2",
  ["p1 light punch"] = "P1_BUTTON1",
  ["p1 medium punch"] = "P1_BUTTON2",
  ["p1 heavy punch"] = "P1_BUTTON3",
  ["p1 punch"] = "P1_BUTTON1",
  ["p1 kick"] = "P1_BUTTON2",
}}

local fields_by_type = {{}}
local function add_field(tok, field)
  if not fields_by_type[tok] then
    fields_by_type[tok] = {{}}
  end
  for _, existing in ipairs(fields_by_type[tok]) do
    if existing == field then return end
  end
  table.insert(fields_by_type[tok], field)
end

local function index_inputs()
  local ioport = manager.machine.ioport
  local tok_to_type = {{}}
  for _, tok in ipairs(tracked) do
    local ok, ipt, ply = pcall(function() return ioport:token_to_input_type(tok) end)
    if ok and ipt then
      tok_to_type[tok] = {{ ipt = ipt, ply = ply or 0 }}
    end
  end

  for _, port in pairs(ioport.ports) do
    for _, field in pairs(port.fields) do
      local matched = nil
      local ok_t, tok = pcall(function() return ioport:input_type_to_token(field.type, field.player) end)
      if ok_t and type(tok) == "string" and #tok > 0 then
        matched = tok
      end
      if not matched then
        local ok_tn, tn = pcall(function() return field.type_name end)
        if ok_tn and type(tn) == "string" and #tn > 0 then
          matched = tn
        end
      end
      if not matched then
        local ftype = field.type
        local fply = field.player or 0
        for t, spec in pairs(tok_to_type) do
          if ftype == spec.ipt and fply == spec.ply then
            matched = t
            break
          end
        end
      end
      if not matched and field.name then
        local lname = string.lower(field.name)
        matched = name_fallback[lname]
      end
      if matched then
        add_field(matched, field)
      end
    end
  end

  local found = {{}}
  for _, tok in ipairs(tracked) do
    if fields_by_type[tok] then
      table.insert(found, tok)
    end
  end
  print("MAME_AUDIT_MATCHED=" .. table.concat(found, ","))
end

local function apply_inputs(f)
  local active = {{}}
  for _, sp in ipairs(spans) do
    if f >= sp.s and f < sp.e then
      for _, tn in ipairs(sp.b) do
        active[tn] = true
      end
    end
  end
  for _, tn in ipairs(tracked) do
    local list = fields_by_type[tn]
    if list then
      local v = active[tn] and 1 or 0
      for _, field in ipairs(list) do
        field:set_value(v)
      end
    end
  end
end

local initialized = false
local frame = 0

{ram_lua}
emu.register_frame_done(function()
  if not initialized then
    index_inputs()
    initialized = true
  end
  if checkpoints[frame] then
    {shot}
  end
  {ram_call}
  frame = frame + 1
  if frame >= total_frames then
    apply_inputs(-1)
    {ram_close}
    manager.machine:exit()
    return
  end
  apply_inputs(frame)
end)
"""


# ---------------------------------------------------------------------------
# Subcommand helpers
# ---------------------------------------------------------------------------


def default_cabemu_dev() -> Path:
    repo_root = Path(__file__).resolve().parent.parent
    rel = repo_root / "target" / "release" / "cabemu-dev"
    if rel.exists():
        return rel
    dbg = repo_root / "target" / "debug" / "cabemu-dev"
    if dbg.exists():
        return dbg
    return rel


def parse_last_json_line(stdout: str) -> dict | None:
    for line in reversed(stdout.splitlines()):
        s = line.strip()
        if s.startswith("{") and s.endswith("}"):
            try:
                return json.loads(s)
            except json.JSONDecodeError:
                continue
    return None


SEVERITY_ORDER = {
    "silent": 100,
    "low_video": 90,
    "stuck_idle_noise": 80,
    "high_dc": 75,
    "clipping": 70,
    "dead_channel": 65,
    "delayed_audio": 60,
    "no_input_delta": 50,
}


def cmd_smoke(args: argparse.Namespace) -> int:
    dev = Path(args.cabemu_dev)
    if not dev.exists():
        print(f"error: cabemu-dev binary not found at {dev}", file=sys.stderr)
        return 2
    rom_dir = Path(args.rom_dir)
    out_dir = Path(args.out)
    out_dir.mkdir(parents=True, exist_ok=True)
    shots_dir = Path(args.shots) if args.shots else None
    if shots_dir:
        shots_dir.mkdir(parents=True, exist_ok=True)

    cat_proc = subprocess.run(
        [str(dev), "catalog", "--json"],
        capture_output=True,
        text=True,
        check=True,
    )
    catalog = json.loads(cat_proc.stdout)

    targets: list[dict] = []
    if args.games:
        wanted = [g.strip() for g in args.games.split(",") if g.strip()]
        by_short = {e.get("shortname", e["id"]): e for e in catalog}
        for g in wanted:
            rom_path = rom_dir / f"{g}.zip"
            if not rom_path.exists():
                print(f"warning: skipping {g} (not found at {rom_path})", file=sys.stderr)
                continue
            entry = by_short.get(g, {"shortname": g, "driver": "unknown", "name": g})
            targets.append({"shortname": g, "driver": entry.get("driver", "unknown"), "rom": rom_path})
    else:
        seen_drivers: set[str] = set()
        for entry in catalog:
            drv = entry.get("driver", "unknown")
            if args.driver and drv != args.driver:
                continue
            if not args.driver and drv in seen_drivers:
                continue
            short = entry.get("shortname", entry["id"])
            rom_path = rom_dir / f"{short}.zip"
            if not rom_path.exists():
                continue
            seen_drivers.add(drv)
            targets.append({"shortname": short, "driver": drv, "rom": rom_path})
            if args.limit and len(targets) >= args.limit:
                break

    if not targets:
        print("error: no matching ROMs found in --rom-dir", file=sys.stderr)
        return 1

    attract_cp = min(args.frames - 1, 239 if args.frames >= 480 else max(1, (args.frames * 2) // 5 - 1))
    last_cp = args.frames - 1

    def run_one(t: dict) -> dict:
        short = t["shortname"]
        cmd = [str(dev), "probe", "--frames", str(args.frames), "--fast-boot"]
        tmp_shot_dir = None
        if shots_dir is not None:
            tmp_shot_dir = shots_dir / f".tmp_{short}"
            cmd += [
                "--screenshot-dir",
                str(tmp_shot_dir),
                "--checkpoints",
                f"{attract_cp},{last_cp}",
            ]
        cmd.append(str(t["rom"]))
        proc = subprocess.run(cmd, capture_output=True, text=True)
        parsed = parse_last_json_line(proc.stdout)
        if tmp_shot_dir is not None and tmp_shot_dir.exists():
            title_ppm = tmp_shot_dir / f"frame_{attract_cp:04d}.ppm"
            game_ppm = tmp_shot_dir / f"frame_{last_cp:04d}.ppm"
            if title_ppm.exists():
                w, h, rgb = read_ppm(title_ppm)
                write_png(shots_dir / f"{short}_title.png", w, h, rgb)
            if game_ppm.exists():
                w, h, rgb = read_ppm(game_ppm)
                write_png(shots_dir / f"{short}_gameplay.png", w, h, rgb)
            shutil.rmtree(tmp_shot_dir, ignore_errors=True)

        if parsed is None:
            return {
                "set": short,
                "driver": t["driver"],
                "returncode": proc.returncode,
                "flags": ["probe_error"],
                "error": proc.stderr.strip()[:240],
                "severity": 120,
            }
        flags = parsed.get("flags", [])
        sev = sum(SEVERITY_ORDER.get(fl, 10) for fl in flags)
        parsed["returncode"] = proc.returncode
        parsed["severity"] = sev
        return parsed

    results: list[dict] = []
    with concurrent.futures.ThreadPoolExecutor(max_workers=max(1, args.jobs)) as ex:
        for res in ex.map(run_one, targets):
            results.append(res)

    results.sort(key=lambda r: (-r.get("severity", 0), r.get("driver", ""), r.get("set", "")))

    json_path = out_dir / "smoke_report.json"
    tsv_path = out_dir / "smoke_report.tsv"
    json_path.write_text(json.dumps(results, indent=2) + "\n", encoding="utf-8")

    cols = [
        "set",
        "driver",
        "severity",
        "flags",
        "attract_ac_rms",
        "ingame_ac_rms",
        "ingame_dc_offset",
        "ingame_clip_ratio",
        "ingame_lr_ratio",
        "ingame_zcr_hz",
        "onset_delay_frames",
        "input_delta_pixels",
    ]
    tsv_lines = ["\t".join(cols)]
    for r in results:
        vals = [
            str(r.get("set", "")),
            str(r.get("driver", "")),
            str(r.get("severity", 0)),
            ",".join(r.get("flags", [])),
            str(r.get("attract_ac_rms", "")),
            str(r.get("ingame_ac_rms", "")),
            str(r.get("ingame_dc_offset", "")),
            str(r.get("ingame_clip_ratio", "")),
            str(r.get("ingame_lr_ratio", "")),
            str(r.get("ingame_zcr_hz", "")),
            str(r.get("onset_delay_frames", "")),
            str(r.get("input_delta_pixels", "")),
        ]
        tsv_lines.append("\t".join(vals))
    tsv_path.write_text("\n".join(tsv_lines) + "\n", encoding="utf-8")

    flagged = [r for r in results if r.get("flags")]
    print(f"smoke: probed {len(results)} games, {len(flagged)} flagged -> {tsv_path}")
    for r in results:
        fl = ",".join(r.get("flags", [])) or "CLEAN"
        print(
            f"  {r.get('set',''):<12} [{r.get('driver',''):<12}] flags={fl:<28} "
            f"ig_ac={r.get('ingame_ac_rms','-')} onset_delay={r.get('onset_delay_frames','-')} "
            f"zcr={r.get('ingame_zcr_hz','-')}Hz"
        )
    return 0


def run_deep_game(
    game: str,
    rom_dir: Path,
    game_out: Path,
    dev: Path,
    mame_bin: Path,
    mame_docker: str | None,
    mame_runner: str,
    mame_version: str,
    expected_mame_version: str,
    cabemu_commit: str,
    total_frames: int,
    fast_boot: bool,
) -> dict:
    """Run Tier 2 closed-box MAME reference comparison for one game."""
    rom_path = rom_dir / f"{game}.zip"
    if not rom_path.exists():
        raise FileNotFoundError(f"ROM not found: {rom_path}")
    game_out.mkdir(parents=True, exist_ok=True)

    attract_frames, spans, labeled_cps = build_deep_schedule(total_frames, fast_boot)
    cp_frames = [f for _, f in labeled_cps]

    inputs_path = game_out / "inputs.json"
    inputs_path.write_text(json.dumps(spans, indent=2) + "\n", encoding="utf-8")

    cab_wav = game_out / "cabemu.wav"
    cab_ppm_dir = game_out / ".cab_ppm"
    if cab_ppm_dir.exists():
        shutil.rmtree(cab_ppm_dir)

    cab_cmd = [
        str(dev),
        "probe",
        "--frames",
        str(total_frames),
        "--inputs-json",
        str(inputs_path),
        "--wav",
        str(cab_wav),
        "--screenshot-dir",
        str(cab_ppm_dir),
        "--checkpoints",
        ",".join(str(f) for f in cp_frames),
    ]
    if fast_boot:
        cab_cmd.append("--fast-boot")
    cab_cmd.append(str(rom_path))
    cab_proc = subprocess.run(cab_cmd, capture_output=True, text=True)
    cab_probe = parse_last_json_line(cab_proc.stdout) or {}

    # Run closed-box MAME (local binary or Docker container) with identical Lua input schedule
    mame_wav = game_out / "mame.wav"
    lua_path = game_out / "mame_driver.lua"
    lua_text = generate_mame_lua(total_frames, spans, cp_frames)
    lua_path.write_text(lua_text, encoding="utf-8")
    with tempfile.TemporaryDirectory(prefix=f"mame_audit_{game}_") as tmp:
        tmp_p = Path(tmp)
        nvram_dir = tmp_p / "nvram"
        cfg_dir = tmp_p / "cfg"
        snap_dir = tmp_p / "snap"
        nvram_dir.mkdir()
        cfg_dir.mkdir()
        snap_dir.mkdir()
        watchdog = max(30, int(math.ceil(total_frames / 60.0)) + 15)
        if mame_docker:
            # Place script and WAV inside mounted /work temp dir so container only accesses /roms:ro and /work:rw
            work_lua = tmp_p / "mame_driver.lua"
            work_lua.write_text(lua_text, encoding="utf-8")
            work_wav = tmp_p / "mame.wav"
            mame_cmd = [
                "docker",
                "run",
                "--rm",
                "--network=none",
                "--user",
                f"{os.getuid()}:{os.getgid()}",
                "-v",
                f"{rom_dir.resolve()}:/roms:ro",
                "-v",
                f"{tmp_p.resolve()}:/work:rw",
                mame_docker,
                "mame",
                game,
                "-rompath",
                "/roms",
                "-video",
                "none",
                "-sound",
                "none",
                "-nothrottle",
                "-skip_gameinfo",
                "-nvram_directory",
                "/work/nvram",
                "-cfg_directory",
                "/work/cfg",
                "-snapshot_directory",
                "/work/snap",
                "-snapname",
                "%i",
                "-wavwrite",
                "/work/mame.wav",
                "-autoboot_delay",
                "0",
                "-autoboot_script",
                "/work/mame_driver.lua",
                "-seconds_to_run",
                str(watchdog),
            ]
            mame_proc = subprocess.run(mame_cmd, capture_output=True, text=True)
            if work_wav.exists():
                shutil.copy2(work_wav, mame_wav)
        else:
            mame_cmd = [
                str(mame_bin),
                game,
                "-rompath",
                str(rom_dir),
                "-video",
                "none",
                "-sound",
                "none",
                "-nothrottle",
                "-skip_gameinfo",
                "-nvram_directory",
                str(nvram_dir),
                "-cfg_directory",
                str(cfg_dir),
                "-snapshot_directory",
                str(snap_dir),
                "-snapname",
                "%i",
                "-wavwrite",
                str(mame_wav),
                "-autoboot_delay",
                "0",
                "-autoboot_script",
                str(lua_path),
                "-seconds_to_run",
                str(watchdog),
            ]
            mame_proc = subprocess.run(mame_cmd, capture_output=True, text=True)
        if mame_proc.returncode != 0 and not mame_wav.exists():
            raise RuntimeError(
                f"MAME failed for {game} (rc={mame_proc.returncode}): {mame_proc.stderr.strip()}"
            )
        mame_matched: list[str] = []
        for line in mame_proc.stdout.splitlines():
            if line.startswith("MAME_AUDIT_MATCHED="):
                raw_m = line.split("=", 1)[1].strip()
                mame_matched = [x for x in raw_m.split(",") if x]
        mame_snaps = sorted(snap_dir.rglob("*.png"))

        # Convert cabemu PPMs and copy MAME snapshots + generate side-by-side compare PNGs
        video_cmps: dict[str, dict] = {}
        for idx, (label, cf) in enumerate(labeled_cps):
            ppm_path = cab_ppm_dir / f"frame_{cf:04d}.ppm"
            cab_png = game_out / f"cabemu_{label}.png"
            mame_png = game_out / f"mame_{label}.png"
            cmp_png = game_out / f"compare_{label}.png"

            cab_img = None
            if ppm_path.exists():
                cab_img = read_ppm(ppm_path)
                write_png(cab_png, cab_img[0], cab_img[1], cab_img[2])

            mame_img = None
            if idx < len(mame_snaps):
                shutil.copy2(mame_snaps[idx], mame_png)
                mame_img = read_png(mame_png)

            if cab_img is not None and mame_img is not None:
                vc = compare_images(cab_img, mame_img)
                vc["frame"] = cf
                video_cmps[label] = vc
                write_compare_png(cab_img, mame_img, cmp_png, vc["diff_bbox_norm"])

    shutil.rmtree(cab_ppm_dir, ignore_errors=True)

    audio_cmp = compare_audio(cab_wav, mame_wav, attract_frames)
    symptoms = diagnose_symptoms(audio_cmp, video_cmps)
    version_match = mame_version == expected_mame_version
    version_mismatch_notice = (
        None
        if version_match
        else (
            f"mame_version_mismatch: ran MAME {mame_version} ({mame_runner}) "
            f"but expected pinned baseline {expected_mame_version}"
        )
    )

    report = {
        "game": game,
        "cabemu_commit": cabemu_commit,
        "mame_runner": mame_runner,
        "mame_version": mame_version,
        "expected_mame_version": expected_mame_version,
        "mame_version_match": version_match,
        "mame_version_mismatch": version_mismatch_notice,
        "mame_inputs_matched": mame_matched,
        "frames": total_frames,
        "attract_frames": attract_frames,
        "fast_boot": fast_boot,
        "cabemu_probe": cab_probe,
        "audio": audio_cmp,
        "video": video_cmps,
        "symptoms": symptoms,
        "verdict": "PASS" if not symptoms else "FLAGGED",
    }
    (game_out / "report.json").write_text(
        json.dumps(report, indent=2) + "\n", encoding="utf-8"
    )
    (game_out / "report.md").write_text(format_report_md(report), encoding="utf-8")
    return report


def format_report_md(r: dict) -> str:
    ca = r["audio"]["cabemu"]
    ma = r["audio"]["mame"]
    ad = r["audio"]["diff"]
    lines = [
        f"# Deep Audit Report: `{r['game']}` ({r['verdict']})",
        "",
        f"- cabemu commit: `{r.get('cabemu_commit', 'unknown')}`",
        f"- MAME reference: `{r.get('mame_version', 'unknown')}` via `{r.get('mame_runner', 'local')}` "
        f"(expected `{r.get('expected_mame_version', EXPECTED_MAME_VERSION)}`, "
        f"match: `{r.get('mame_version_match', False)}`)",
        f"- Frames: `{r['frames']}` (attract: `{r['attract_frames']}`, fast_boot: `{r['fast_boot']}`)",
        f"- Tier 1 probe flags: `{', '.join(r['cabemu_probe'].get('flags', [])) or 'none'}`",
    ]
    if r.get("mame_version_mismatch"):
        lines.append(f"- Notice: `{r['mame_version_mismatch']}`")
    lines += [
        "",
        "## Symptoms",
        "",
    ]
    if r["symptoms"]:
        for s in r["symptoms"]:
            lines.append(f"- `{s}`")
    else:
        lines.append("- None (audio and video match closed-box MAME reference within thresholds)")

    lines += [
        "",
        "## Audio Comparison (cabemu vs MAME)",
        "",
        "| Metric | cabemu | MAME | Ratio / Delta |",
        "|---|---:|---:|---:|",
        f"| Idle AC RMS | {ca['idle']['ac_rms']} | {ma['idle']['ac_rms']} | - |",
        f"| Idle DC offset | {ca['idle']['dc_offset']} | {ma['idle']['dc_offset']} | - |",
        f"| In-game AC RMS | {ca['ingame']['ac_rms']} | {ma['ingame']['ac_rms']} | {ad['ingame_ac_rms_ratio']}x |",
        f"| In-game DC offset | {ca['ingame']['dc_offset']} | {ma['ingame']['dc_offset']} | - |",
        f"| In-game clip count | {ca['ingame']['clip_count']} | {ma['ingame']['clip_count']} | - |",
        f"| L/R balance ratio | {ca['ingame']['lr_ratio']} | {ma['ingame']['lr_ratio']} | - |",
        f"| Post-coin onset (ms) | {ca['onset_ms']} | {ma['onset_ms']} | {ad['onset_delta_ms']} ms |",
        f"| Spectral centroid (Hz) | {ca['spectral']['spectral_centroid_hz']} | {ma['spectral']['spectral_centroid_hz']} | {ad['centroid_ratio']}x |",
        f"| ZCR (Hz) | {ca['ingame']['zcr_hz']} | {ma['ingame']['zcr_hz']} | {ad['zcr_ratio']}x |",
        f"| Envelope tempo (Hz) | {ca['spectral']['envelope_tempo_hz']} | {ma['spectral']['envelope_tempo_hz']} | {ad['envelope_tempo_ratio']}x |",
        f"| Octave cosine sim | - | - | {ad['spectral_cosine_sim']} |",
        "",
        "## Video Comparison (cabemu vs MAME)",
        "",
        "| Checkpoint | Frame | Size (cab / MAME) | MAE | Bright diff | Hist L1 | Diff bbox |",
        "|---|---:|---|---:|---:|---:|---|",
    ]
    for label, vc in r["video"].items():
        sz = f"{vc['cab_size'][0]}x{vc['cab_size'][1]} / {vc['mame_size'][0]}x{vc['mame_size'][1]}"
        lines.append(
            f"| {label} | {vc['frame']} | {sz} | {vc['mae']:.3f} | "
            f"{vc['bright_diff_ratio']:.2f} | {vc['rgb_hist_l1']:.3f} | {vc['diff_bbox_norm']} |"
        )
    lines.append("")
    return "\n".join(lines)


def cmd_deep(args: argparse.Namespace) -> int:
    dev = Path(args.cabemu_dev)
    if not dev.exists():
        print(f"error: cabemu-dev binary not found at {dev}", file=sys.stderr)
        return 2
    mame_docker = args.mame_docker or os.environ.get("CABEMU_MAME_DOCKER") or None
    mame_bin = Path(args.mame_bin or os.environ.get("CABEMU_MAME_BIN") or "/usr/games/mame")
    if not mame_docker and not mame_bin.exists():
        print(f"error: MAME binary not found at {mame_bin}", file=sys.stderr)
        return 2

    mame_runner, mame_version = probe_mame_version(mame_bin, mame_docker)
    expected_ver = args.expected_mame_version
    if mame_version != expected_ver:
        msg = (
            f"mame_version_mismatch: detected MAME {mame_version} ({mame_runner}), "
            f"expected pinned baseline {expected_ver}"
        )
        if args.strict_mame_version:
            print(f"error: {msg}", file=sys.stderr)
            return 2
        print(f"warning: {msg}", file=sys.stderr)

    cabemu_commit = detect_cabemu_commit()
    rom_dir = Path(args.rom_dir)
    out_dir = Path(args.out)
    out_dir.mkdir(parents=True, exist_ok=True)

    reports = []
    for game in args.games:
        rep = run_deep_game(
            game=game,
            rom_dir=rom_dir,
            game_out=out_dir / game,
            dev=dev,
            mame_bin=mame_bin,
            mame_docker=mame_docker,
            mame_runner=mame_runner,
            mame_version=mame_version,
            expected_mame_version=expected_ver,
            cabemu_commit=cabemu_commit,
            total_frames=args.frames,
            fast_boot=args.fast_boot,
        )
        reports.append(rep)
        sym = "; ".join(rep["symptoms"]) if rep["symptoms"] else "NONE"
        print(
            f"deep [{rep['verdict']:<7}] {game:<12} mame={mame_version}({mame_runner}) "
            f"match={rep['mame_version_match']} symptoms: {sym}"
        )

    (out_dir / "summary.json").write_text(
        json.dumps(reports, indent=2) + "\n", encoding="utf-8"
    )
    return 0


# ---------------------------------------------------------------------------
# Parity: frame-by-frame comparison with MAME from power on
# ---------------------------------------------------------------------------

PARITY_EVERY = 30
# cabemu's pictures are taken this often, to find a shift in time.
PARITY_STEP = 5
# MAME boots this long first, to write the NVRAM that a first boot sets up.
PARITY_WARM = 1200
# An input the Lua script sets at the end of MAME's frame N reaches the game in
# that frame's vertical blank, which cabemu counts as part of frame N - 1. So
# cabemu gets each input this many frames earlier (measured on 1941, sf2ce and
# pacman: -1 lines play up, 0 does not).
PARITY_INPUT_LEAD = 1
# A pixel differs when one channel is off by more than this (palette rounding).
PARITY_PIXEL_TOLERANCE = 24
# Share of differing pixels up to which two frames are the same picture, and up
# to which they are near (a few stars or a flickering sprite).
PARITY_SAME = 0.001
PARITY_NEAR = 0.02


def run_mame_reference(
    game: str,
    rom_dir: Path,
    work: Path,
    total_frames: int,
    spans: list[dict],
    cp_frames: list[int],
    mame_bin: Path,
    mame_docker: str | None,
    warm_frames: int = 0,
    ram_dump: bool = False,
    ram_point: str = "frame",
    raw_frames: bool = False,
) -> tuple[list[Path], Path, list[str], str]:
    """Run MAME with the input schedule and save a snapshot at each checkpoint.

    With `warm_frames`, MAME first runs that long untouched and exits, so that
    the run compared starts with the NVRAM a first boot writes (a Williams
    board's factory settings, a Neo Geo's backup RAM), as cabemu does.

    Returns (snapshots in checkpoint order, WAV path, matched inputs, stderr)."""
    work.mkdir(parents=True, exist_ok=True)
    if warm_frames > 0:
        warm = work / "warm"
        run_mame_reference(game, rom_dir, warm, warm_frames, [], [], mame_bin, mame_docker)
        if (warm / "nvram").exists():
            shutil.copytree(warm / "nvram", work / "nvram", dirs_exist_ok=True)
        shutil.rmtree(warm, ignore_errors=True)
    for sub in ("nvram", "cfg", "snap"):
        (work / sub).mkdir(exist_ok=True)
    lua = work / "mame_driver.lua"
    watchdog = max(30, int(math.ceil(total_frames / 50.0)) + 15)
    root = "/work" if mame_docker else str(work)
    lua.write_text(
        generate_mame_lua(total_frames, spans, cp_frames, root if ram_dump else None, ram_point,
                          root if raw_frames else None),
        encoding="utf-8",
    )
    if mame_docker:
        prefix = [
            "docker", "run", "--rm", "--network=none",
            "--user", f"{os.getuid()}:{os.getgid()}",
            "-v", f"{rom_dir.resolve()}:/roms:ro",
            "-v", f"{work.resolve()}:/work:rw",
            mame_docker, "mame",
        ]
        root, roms = "/work", "/roms"
    else:
        prefix = [str(mame_bin)]
        root, roms = str(work), str(rom_dir)
    cmd = prefix + [
        game, "-rompath", roms, "-homepath", root, "-noreadconfig",
        "-video", "none", "-sound", "none", "-nothrottle", "-skip_gameinfo",
        "-nvram_directory", f"{root}/nvram", "-cfg_directory", f"{root}/cfg",
        "-snapshot_directory", f"{root}/snap", "-snapname", "%i",
        "-wavwrite", f"{root}/mame.wav",
        "-autoboot_delay", "0", "-autoboot_script", f"{root}/mame_driver.lua",
        "-seconds_to_run", str(watchdog),
    ]
    proc = subprocess.run(cmd, capture_output=True, text=True)
    matched: list[str] = []
    for line in proc.stdout.splitlines():
        if line.startswith("MAME_AUDIT_MATCHED="):
            matched = [x for x in line.split("=", 1)[1].strip().split(",") if x]
    snaps = sorted((work / "snap").rglob("*.png"))
    return snaps, work / "mame.wav", matched, proc.stderr.strip()


def _load_rgb(path: Path):
    """Load a PPM or PNG as a numpy uint8 array (h, w, 3)."""
    import numpy as np
    from PIL import Image

    with Image.open(path) as im:
        return np.asarray(im.convert("RGB"), dtype=np.uint8)


def _geometries(cab_shape, mame_shape) -> list[tuple]:
    """Ways to line cabemu's picture up with MAME's: (scale_y, scale_x, dy, dx).

    A dimension that is a whole multiple of the other is scaled; a small
    difference is a crop, tried at every offset."""
    ch, cw = cab_shape[:2]
    mh, mw = mame_shape[:2]
    if (cw > ch) != (mw > mh) and cw != ch and mw != mh:
        return []

    def axis(c: int, m: int) -> list[tuple[int, int]]:
        if c == m:
            return [(1, 0)]
        if m % c == 0:
            return [(m // c, 0)]
        if c % m == 0:
            return [(-(c // m), 0)]
        if abs(c - m) <= 24:
            return [(1, d) for d in range(-abs(c - m), abs(c - m) + 1)]
        return [(0, 0)]

    return [(sy, sx, dy, dx) for sy, dy in axis(ch, mh) for sx, dx in axis(cw, mw)]


def _apply_geometry(cab, mame, geo):
    """Return (cabemu view, MAME view) of the same shape for one geometry."""
    import numpy as np

    sy, sx, dy, dx = geo
    c = cab
    mh, mw = mame.shape[:2]

    def scale(img, axis_n: int, factor: int, target: int):
        n = img.shape[axis_n]
        if factor == 0:
            idx = np.minimum(n - 1, (np.arange(target) * n) // target)
        elif factor > 0:
            idx = np.arange(n * factor) // factor
        else:
            idx = np.arange(0, n, -factor)
        return np.take(img, idx, axis=axis_n)

    m = mame

    def shrink(img, axis_n: int, factor: int):
        # MAME draws this dimension `factor` times finer (Galaxian's stars are one
        # such pixel wide): keep the brightest of each group, at cabemu's size.
        n = img.shape[axis_n] // factor * factor
        img = np.take(img, np.arange(n), axis=axis_n)
        shape = list(img.shape)
        shape[axis_n : axis_n + 1] = [n // factor, factor]
        grouped = img.reshape(shape)
        lum = grouped.astype(np.int32).sum(axis=-1)
        pick = lum.argmax(axis=axis_n + 1)
        return np.take_along_axis(grouped, np.expand_dims(np.expand_dims(pick, axis_n + 1), -1), axis=axis_n + 1).squeeze(axis_n + 1)

    if sy > 1:
        m = shrink(m, 0, sy)
    elif sy != 1:
        c = scale(c, 0, sy, mh)
    if sx > 1:
        m = shrink(m, 1, sx)
    elif sx != 1:
        c = scale(c, 1, sx, mw)
    # Crop both to their overlap, with cabemu moved by (dy, dx).
    def overlap(a_len: int, b_len: int, d: int) -> tuple[slice, slice]:
        a0 = max(0, -d)
        b0 = max(0, d)
        n = min(a_len - a0, b_len - b0)
        return slice(a0, a0 + n), slice(b0, b0 + n)

    cy, my = overlap(c.shape[0], m.shape[0], dy)
    cx, mx = overlap(c.shape[1], m.shape[1], dx)
    return c[cy, cx], m[my, mx]


def _distances(cab, mame, geo) -> tuple[float, float]:
    """(pixels, palette): the share of pixels where a channel differs by more
    than the tolerance, and the share of those differences that one consistent
    colour mapping explains (each of cabemu's colours turning into one MAME
    colour everywhere), which marks a palette difference, not other content."""
    import numpy as np

    c, m = _apply_geometry(cab, mame, geo)
    if c.size == 0:
        return 1.0, 0.0
    diff = (np.abs(c.astype(np.int16) - m.astype(np.int16)).max(axis=2) > PARITY_PIXEL_TOLERANCE)
    pixels = float(diff.mean())
    if not diff.any():
        return 0.0, 0.0
    ck = (c[..., 0].astype(np.int64) << 16) | (c[..., 1].astype(np.int64) << 8) | c[..., 2]
    mk = (m[..., 0].astype(np.int64) << 16) | (m[..., 1].astype(np.int64) << 8) | m[..., 2]
    pairs, counts = np.unique((ck << 24 | mk).ravel(), return_counts=True)
    pc = pairs >> 24
    # For each cabemu colour, its most common MAME colour and how consistent that is.
    order = np.lexsort((-counts, pc))
    pc_s, pairs_s, counts_s = pc[order], pairs[order], counts[order]
    first = np.ones(len(pc_s), dtype=bool)
    first[1:] = pc_s[1:] != pc_s[:-1]
    totals = np.add.reduceat(counts_s, np.flatnonzero(first))
    dominant = pairs_s[first]
    consistent = dominant[counts_s[first] >= 0.9 * totals]
    pair_of = (ck << 24 | mk)[diff]
    explained = float(np.isin(pair_of, consistent).mean())
    return pixels, explained


def _choose_geometry(cab_frames: dict, mame_frames: dict):
    """The geometry under which lit frame pairs at the same frame agree best."""
    pairs = [
        (cab_frames[f], m)
        for f, m in mame_frames.items()
        if f in cab_frames and (m.max(axis=2) > 32).mean() > 0.01
    ][:: 4][:12]
    if not pairs:
        pairs = [(cab_frames[f], m) for f, m in mame_frames.items() if f in cab_frames][:4]
    if not pairs:
        return None
    geos = _geometries(pairs[0][0].shape, pairs[0][1].shape)
    if not geos:
        return None
    if len(geos) == 1:
        return geos[0]
    return min(geos, key=lambda g: sum(_distances(c, m, g)[0] for c, m in pairs))


def read_raw_frames(path: Path) -> dict:
    """MAME's raw frames from the Lua script: {frame: (h, w, 3) RGB array}."""
    import numpy as np

    out = {}
    if not path.exists():
        return out
    data = path.read_bytes()
    pos = 0
    while pos + 8 <= len(data):
        frame, w, h = struct.unpack_from("<IHH", data, pos)
        pos += 8
        n = w * h * 4
        if pos + n > len(data):
            break
        px = np.frombuffer(data, dtype=np.uint8, count=n, offset=pos).reshape(h, w, 4)
        out[frame] = px[:, :, 2::-1].copy()
        pos += n
    return out


def _run_cabemu(dev: str, rom_path: Path, total: int, spans: list[dict], cps: list[int], work: Path,
                wav: Path | None, rotation: str = "auto"):
    """Run cabemu-dev probe with an input schedule; return ({frame: picture}, stdout, stderr)."""
    work.mkdir(parents=True, exist_ok=True)
    inputs = work / "inputs.json"
    inputs.write_text(json.dumps(spans) + "\n", encoding="utf-8")
    shots = work / "shots"
    cmd = [dev, "probe", "--frames", str(total), "--inputs-json", str(inputs), "--rotation", rotation,
           "--screenshot-dir", str(shots), "--checkpoints", ",".join(str(f) for f in sorted(set(cps)))]
    if wav is not None:
        cmd += ["--wav", str(wav)]
    cmd.append(str(rom_path))
    proc = subprocess.run(cmd, capture_output=True, text=True, timeout=1800)
    frames = {}
    for f in set(cps):
        ppm = shots / f"frame_{f:04d}.ppm"
        if ppm.exists():
            frames[f] = _load_rgb(ppm)
    shutil.rmtree(shots, ignore_errors=True)
    return frames, proc.stdout, proc.stderr


def _shift_spans(spans: list[dict], offset: int) -> list[dict]:
    return [
        {**sp, "start": max(0, sp["start"] + offset), "end": max(0, sp["end"] + offset)}
        for sp in spans
        if sp["end"] + offset > 0
    ]


def run_parity_game(
    game: str,
    driver: str,
    rom_dir: str,
    out_dir: str,
    work_root: str,
    dev: str,
    mame_bin: str,
    mame_docker: str | None,
    attract_frames: int,
    play_frames: int,
    offset: int = 0,
    lead: int = PARITY_INPUT_LEAD,
) -> dict:
    """Compare one game's pictures and sound with MAME's from power on.

    MAME's picture is taken every PARITY_EVERY frames, raw; cabemu's at the same frames
    moved by `offset` (cabemu frame minus MAME frame, from `sync`), in one run whose inputs
    come `lead` frames earlier. Working files go under `work_root`."""
    import numpy as np
    from PIL import Image

    game_out = Path(out_dir) / game
    work = Path(work_root) / game
    for d in (game_out, work):
        if d.exists():
            shutil.rmtree(d)
    game_out.mkdir(parents=True)
    work.mkdir(parents=True)
    rom_path = Path(rom_dir) / f"{game}.zip"
    total = attract_frames + play_frames
    _, spans, _ = build_deep_schedule(total, False, attract=attract_frames)
    mame_cps = list(range(PARITY_EVERY - 1, total, PARITY_EVERY))
    result: dict = {"game": game, "driver": driver, "frames": total, "attract_frames": attract_frames,
                    "offset": offset, "input_lead": lead}
    try:
        _, _, matched, mame_err = run_mame_reference(
            game, Path(rom_dir), work / "mame", total, spans, mame_cps, Path(mame_bin), mame_docker,
            warm_frames=PARITY_WARM, raw_frames=True,
        )
        result["mame_inputs_matched"] = matched
        mame_frames = read_raw_frames(work / "mame" / "frames.bin")
        if not mame_frames:
            result["verdict"] = "MAME_FAILED"
            result["error"] = mame_err[-400:]
            return result
        mame_wav = work / "mame" / "mame.wav"
        cab_wav = work / "cabemu.wav"
        mame_cps = sorted(mame_frames)
        cab_total = total + max(0, offset)
        cab_cps = [f + offset for f in mame_cps if 0 <= f + offset < cab_total]
        shots, out1, err1 = _run_cabemu(dev, rom_path, cab_total, _shift_spans(spans, offset - lead),
                                        cab_cps, work / "cab", cab_wav, rotation="0")
        result["cabemu_probe"] = parse_last_json_line(out1) or {}
        cab_frames = {f - offset: c for f, c in shots.items()}
        if not cab_frames:
            result["verdict"] = "CABEMU_FAILED"
            result["error"] = err1[-400:]
            return result
        geo = _choose_geometry(cab_frames, mame_frames)
        any_cab = next(iter(cab_frames.values()))
        any_mame = next(iter(mame_frames.values()))
        result["sizes"] = {"cabemu": [any_cab.shape[1], any_cab.shape[0]], "mame": [any_mame.shape[1], any_mame.shape[0]]}
        if geo is None:
            result["verdict"] = "ORIENTATION"
            return result
        result["geometry"] = list(geo)

        rows = []
        for f in mame_cps:
            m, c = mame_frames.get(f), cab_frames.get(f)
            if m is None or c is None:
                continue
            pixels, palette = _distances(c, m, geo)
            if pixels <= PARITY_SAME:
                state = "same"
            elif pixels <= PARITY_NEAR:
                state = "near"
            elif palette >= 0.9:
                state = "palette"
            else:
                state = "different"
            rows.append({
                "frame": f, "state": state, "pixels": round(pixels, 4), "palette": round(palette, 3),
                "cab_lit": round(float((c.max(axis=2) > 32).mean()), 3),
                "mame_lit": round(float((m.max(axis=2) > 32).mean()), 3),
            })
        result["checkpoints"] = rows

        def share(pred, rs):
            return round(sum(1 for r in rs if pred(r)) / max(1, len(rs)), 3)

        same = lambda r: r["state"] in ("same", "near", "palette")  # noqa: E731
        attract_rows = [r for r in rows if r["frame"] < attract_frames]
        play_rows = [r for r in rows if r["frame"] >= attract_frames]
        result["exact"] = share(lambda r: r["pixels"] == 0.0, rows)
        result["same"] = share(same, rows)
        result["strictly_same"] = share(lambda r: r["state"] == "same", rows)
        result["near"] = share(lambda r: r["state"] == "near", rows)
        result["palette"] = share(lambda r: r["state"] == "palette", rows)
        result["attract_same"] = share(same, attract_rows)
        result["play_same"] = share(same, play_rows)
        first = next((r for r in rows if not same(r)), None)
        result["first_divergence"] = first["frame"] if first else None
        blank = sum(1 for r in rows if r["cab_lit"] < 0.01 and r["mame_lit"] > 0.05)

        differing = [r for r in rows if r["state"] not in ("same", "near")] or [r for r in rows if r["state"] == "near"]
        for r in differing[:: max(1, len(differing) // 6)][:6]:
            f = r["frame"]
            cv, mv = _apply_geometry(cab_frames[f], mame_frames[f], geo)
            Image.fromarray(np.concatenate([cv, mv], axis=1)).save(game_out / f"cabemu_vs_mame_{f:04d}.png")

        audio_symptoms: list[str] = []
        if cab_wav.exists() and mame_wav.exists():
            audio = compare_audio(cab_wav, mame_wav, attract_frames)
            result["audio"] = audio
            audio_symptoms = diagnose_symptoms(audio, {})
        else:
            audio_symptoms = ["AUDIO_MISSING_WAV"]
        result["audio_symptoms"] = audio_symptoms

        if blank >= len(rows) // 2:
            verdict = "BLANK"
        elif result["exact"] == 1.0:
            verdict = "EXACT"
        elif result["strictly_same"] == 1.0:
            verdict = "SAME"
        elif result["same"] == 1.0:
            verdict = "CLOSE"
        elif result["same"] >= 0.5:
            verdict = "PARTLY"
        else:
            verdict = "DIFFERENT"
        if result["palette"] > 0.2:
            verdict += "+PALETTE"
        if audio_symptoms:
            verdict += "+AUDIO"
        result["verdict"] = verdict
        return result
    except Exception as exc:  # noqa: BLE001 - one game must not stop the sweep
        result["verdict"] = "ERROR"
        result["error"] = f"{type(exc).__name__}: {exc}"[-400:]
        return result
    finally:
        shutil.rmtree(work, ignore_errors=True)
        (game_out / "report.json").write_text(json.dumps(result, indent=2) + "\n", encoding="utf-8")


def cmd_parity(args: argparse.Namespace) -> int:
    dev = Path(args.cabemu_dev)
    if not dev.exists():
        print(f"error: cabemu-dev binary not found at {dev}", file=sys.stderr)
        return 2
    mame_docker = args.mame_docker or os.environ.get("CABEMU_MAME_DOCKER") or None
    mame_bin = Path(args.mame_bin or os.environ.get("CABEMU_MAME_BIN") or "/usr/games/mame")
    runner, version = probe_mame_version(mame_bin, mame_docker)
    if version != args.expected_mame_version:
        print(f"error: MAME {version} ({runner}); parity needs {args.expected_mame_version}", file=sys.stderr)
        return 2
    catalog = json.loads(subprocess.run([str(dev), "catalog", "--json"], capture_output=True, text=True, check=True).stdout)
    driver_of = {e.get("shortname", e["id"]): e.get("driver", "unknown") for e in catalog}
    games: list[str] = list(args.games)
    if args.games_file:
        games += [ln.strip() for ln in Path(args.games_file).read_text().splitlines() if ln.strip() and not ln.startswith("#")]
    rom_dir = Path(args.rom_dir)
    games = [g for g in games if (rom_dir / f"{g}.zip").exists()]
    out_dir = Path(args.out)
    out_dir.mkdir(parents=True, exist_ok=True)
    work_root = Path(args.work_dir or os.environ.get("CABEMU_WORK") or out_dir / "work")
    timing: dict[str, tuple[int, int]] = {}
    if args.sync:
        for g in json.loads(Path(args.sync).read_text())["games"]:
            if g.get("offset") is not None:
                timing[g["game"]] = (int(g["offset"]), int(g.get("input_lead") if g.get("input_lead") is not None else 0))
    commit = detect_cabemu_commit()
    print(f"parity: {len(games)} games, cabemu {commit}, MAME {version} ({runner}), {args.jobs} at a time", flush=True)
    results = []
    with concurrent.futures.ProcessPoolExecutor(max_workers=max(1, args.jobs)) as ex:
        futs = {
            ex.submit(
                run_parity_game, g, driver_of.get(g, "unknown"), str(rom_dir), str(out_dir), str(work_root),
                str(dev), str(mame_bin), mame_docker, args.attract, args.play,
                *timing.get(g, (0, PARITY_INPUT_LEAD)),
            ): g
            for g in games
        }
        for n, fut in enumerate(concurrent.futures.as_completed(futs), 1):
            r = fut.result()
            results.append(r)
            print(f"[{n}/{len(games)}] {r['game']:<10} {r['driver']:<14} {r.get('verdict')} "
                  f"exact={r.get('exact')} same={r.get('strictly_same')} near={r.get('near')} match={r.get('same')} attract={r.get('attract_same')} "
                  f"play={r.get('play_same')} palette={r.get('palette')} offset={r.get('offset')} "
                  f"first={r.get('first_divergence')} {'; '.join(r.get('audio_symptoms', []))}",
                  flush=True)
    results.sort(key=lambda r: (r["driver"], r["game"]))
    (out_dir / "parity.json").write_text(json.dumps({"cabemu": commit, "mame": version, "games": results}, indent=2) + "\n", encoding="utf-8")
    cols = ["game", "driver", "verdict", "exact", "strictly_same", "near", "same", "attract_same", "play_same",
            "palette", "offset", "input_lead", "first_divergence", "sizes", "geometry", "audio_symptoms", "error"]
    with (out_dir / "parity.tsv").open("w", encoding="utf-8") as fh:
        fh.write("\t".join(cols) + "\n")
        for r in results:
            vals = []
            for c in cols:
                v = r.get(c, "")
                if isinstance(v, list):
                    v = "; ".join(str(x) for x in v)
                vals.append(str(v if v is not None else "").replace("\t", " ").replace("\n", " "))
            fh.write("\t".join(vals) + "\n")
    tally: dict[str, int] = {}
    for r in results:
        tally[r.get("verdict", "?")] = tally.get(r.get("verdict", "?"), 0) + 1
    print("verdicts:", ", ".join(f"{k} {v}" for k, v in sorted(tally.items(), key=lambda x: -x[1])))
    return 0


# ---------------------------------------------------------------------------
# Sync: RAM lockstep with MAME, frame by frame, from the first frame they agree
# ---------------------------------------------------------------------------

SYNC_RUN = 10  # equal frames in a row, with RAM changing, that make a sync point
SYNC_WINDOW = 900  # largest offset searched between the two, in frames
SYNC_BLIP = 8  # frames in a row that differ before the two count as parted
SYNC_HOLD = 120  # frames in step that make a sync point good enough to stop looking


class RamDump:
    """Fixed-size RAM records, one per frame."""

    def __init__(self, data: bytes, size: int):
        self.data = data
        self.size = size
        self.frames = len(data) // size if size else 0

    def __getitem__(self, i: int) -> bytes:
        return self.data[i * self.size:(i + 1) * self.size]


def _swap16(b: bytes) -> bytes:
    a = bytearray(b)
    a[0::2], a[1::2] = b[1::2], b[0::2]
    return bytes(a)


def _address_of(ranges: list[tuple[int, int]], pos: int) -> int:
    off = 0
    for start, end in ranges:
        n = end - start + 1
        if pos < off + n:
            return start + pos - off
        off += n
    return -1


def locate_ram(cab: RamDump, mame: RamDump, ranges: list[tuple[int, int]]) -> tuple[int, bool, bool] | None:
    """Where cabemu's RAM sits in MAME's: (byte position, byte-swapped, exact).

    cabemu's RAM nearly always starts where one of MAME's RAM ranges starts, so
    those positions come first: each of MAME's frames is indexed by its bytes
    there, and each of cabemu's frames looked up. Failing that, MAME's frames
    are searched for cabemu's anywhere. When no frame is ever equal (the two
    part at once), the position whose bytes agree most is returned, not exact."""
    n = cab.size
    starts = []
    off = 0
    for start, end in ranges:
        if off + n <= mame.size:
            starts.append(off)
        off += end - start + 1
    for swap in (False, True):
        conv = _swap16 if swap else (lambda b: b)
        cab_set = {}
        for j in range(cab.frames):
            b = conv(cab[j])
            if len(set(b)) >= 4:
                cab_set.setdefault(b, j)
        scored = []
        for pos in starts:
            hits = {mame[i][pos:pos + n] for i in range(mame.frames)} & cab_set.keys()
            if hits:
                scored.append((len(hits), pos))
        if scored:
            return max(scored)[1], swap, True
    for swap in (False, True):
        conv = _swap16 if swap else (lambda b: b)
        for j in range(0, cab.frames, max(1, cab.frames // 60)):
            needle = conv(cab[j])
            if len(set(needle)) < 4:
                continue
            for i in range(max(0, j - SYNC_WINDOW), min(mame.frames, j + SYNC_WINDOW), 5):
                pos = mame[i].find(needle)
                if pos >= 0:
                    return pos, swap, True
    best = None
    for pos in starts:
        for swap in (False, True):
            conv = _swap16 if swap else (lambda b: b)
            score = 0
            for j in range(30, min(cab.frames, mame.frames), max(1, cab.frames // 40)):
                c, m = conv(cab[j]), mame[j][pos:pos + n]
                score += sum(1 for x, y in zip(c, m) if x == y)
            if best is None or score > best[0]:
                best = (score, pos, swap)
    return (best[1], best[2], False) if best else None


SYNC_PAGE = 256  # bytes of cabemu's RAM placed on their own when the whole does not fit


def _matrix(dump: RamDump, swap: bool = False):
    """A dump as a (frames, bytes) array, byte-swapped by 16-bit word when asked."""
    import numpy as np

    a = np.frombuffer(dump.data[: dump.frames * dump.size], dtype=np.uint8).reshape(dump.frames, dump.size)
    if swap:
        a = a.reshape(dump.frames, -1, 2)[:, :, ::-1].reshape(dump.frames, dump.size)
    return a


def sync_mask(game: str) -> set[int]:
    """The addresses that tools/sync-mask.tsv leaves out for `game`."""
    path = Path(__file__).resolve().parent / "sync-mask.tsv"
    out: set[int] = set()
    if not path.exists():
        return out
    for ln in path.read_text(encoding="utf-8").splitlines():
        if not ln.strip() or ln.startswith("#"):
            continue
        fields = ln.split("\t")
        if fields[0] != game or len(fields) < 2:
            continue
        for part in fields[1].split(","):
            lo, _, hi = part.strip().partition("-")
            out.update(range(int(lo, 16), int(hi or lo, 16) + 1))
    return out


def map_columns(cab: RamDump, mame: RamDump, ranges: list[tuple[int, int]]):
    """Which of MAME's RAM bytes each of cabemu's compares with: (cabemu columns, MAME
    columns, byte-swapped, how). The whole of cabemu's RAM in one place first; else each
    SYNC_PAGE bytes on their own, looked up by content over all frames (a buffer larger than
    the RAM the board maps, or RAM in pieces). Pages that never match are left out."""
    import numpy as np

    loc = locate_ram(cab, mame, ranges)
    if loc is not None and loc[2]:
        pos, swap, _ = loc
        return slice(0, cab.size), slice(pos, pos + cab.size), swap, "whole"
    best = None
    for swap in (False, True):
        c = _matrix(cab, swap)
        m = _matrix(mame)
        page = min(SYNC_PAGE, cab.size)
        index: dict[bytes, set[int]] = {}
        for start in range(0, mame.size - page + 1, page // 2 if page >= 2 else 1):
            col = m[:, start:start + page]
            for i in range(0, mame.frames, 2):
                row = col[i].tobytes()
                if len(set(row)) >= 4:
                    index.setdefault(row, set()).add(start)
        cab_cols, mame_cols = [], []
        for p0 in range(0, cab.size - page + 1, page):
            votes: dict[int, int] = {}
            for j in range(0, cab.frames, 2):
                row = c[j, p0:p0 + page].tobytes()
                for start in index.get(row, ()):
                    votes[start] = votes.get(start, 0) + 1
            if votes:
                start, n = max(votes.items(), key=lambda x: x[1])
                if n >= 3:
                    cab_cols.extend(range(p0, p0 + page))
                    mame_cols.extend(range(start, start + page))
        if cab_cols and (best is None or len(cab_cols) > len(best[0])):
            best = (cab_cols, mame_cols, swap)
    if best:
        return np.array(best[0]), np.array(best[1]), best[2], "pages"
    if loc is not None:
        pos, swap, _ = loc
        return slice(0, cab.size), slice(pos, pos + cab.size), swap, "closest"
    return None


def find_sync(c, m, limit: int) -> tuple[int, int] | None:
    """The sync point: a (cabemu frame, MAME frame) from which SYNC_RUN frames in a row are
    equal, with the RAM changing between them. Of those, the first that then stays in step
    SYNC_HOLD frames, or else the one that stays in step longest (cold boot, such as a RAM
    test, can part and rejoin)."""
    rows_m = [m[i].tobytes() for i in range(min(m.shape[0], limit + SYNC_WINDOW))]
    rows_c = [c[j].tobytes() for j in range(c.shape[0])]
    index: dict[bytes, list[int]] = {}
    for i, r in enumerate(rows_m):
        index.setdefault(r, []).append(i)
    best = None
    for j in range(min(len(rows_c), limit)):
        for i in index.get(rows_c[j], [])[:64]:
            run = 0
            seen = set()
            while j + run < len(rows_c) and i + run < m.shape[0]:
                mr = rows_m[i + run] if i + run < len(rows_m) else m[i + run].tobytes()
                if rows_c[j + run] != mr:
                    break
                if len(seen) < 3:
                    seen.add(mr)
                run += 1
            if run < SYNC_RUN or len(seen) < 3:
                continue
            if run >= SYNC_HOLD:
                return j, i
            if best is None or run > best[2]:
                best = (j, i, run)
    return (best[0], best[1]) if best else None


def _divergence(c, m, offset: int, start: int, end: int, addrs) -> dict:
    """From cabemu frame `start` (in sync), the first frame whose RAM differs for good,
    what differs, and whether it spreads.

    A blip is a run of frames that differ and are equal again within SYNC_BLIP frames.
    Differences that stay in the bytes that differed first (uninitialised registers saved
    on the stack, scratch bytes) are contained; the frame where other bytes start to differ
    is where the game itself parts."""
    import numpy as np

    last = min(end, c.shape[0], m.shape[0] + offset)
    if last <= start:
        return {"first": None, "blips": 0, "first_blip": None}
    cs = c[start:last]
    ms = m[start - offset:last - offset]
    diff = cs != ms
    equal = ~diff.any(axis=1)
    blips = []
    first = None
    k = 0
    n_eq = len(equal)
    while k < n_eq:
        if equal[k]:
            k += 1
            continue
        n = 0
        while k + n < n_eq and not equal[k + n]:
            n += 1
        if n >= SYNC_BLIP or k + n >= n_eq:
            first = k
            break
        blips.append(start + k - offset)
        k += n
    info = {"blips": len(blips), "first_blip": blips[0] if blips else None}
    if first is None:
        return {"first": None, **info}

    def sample(row, cols, hist=False):
        out = []
        for i, k in enumerate(cols[:12]):
            k = int(k)
            e = {"address": f"{int(addrs[k]):#06x}", "cabemu": f"{int(cs[row][k]):02x}", "mame": f"{int(ms[row][k]):02x}"}
            if hist and i < 4:
                h = {}
                for name, col in (("cabemu", cs[:, k]), ("mame", ms[:, k])):
                    seen, prev = [], None
                    for f in range(max(0, row - 600), row + 1):
                        v = int(col[f])
                        if v != prev:
                            seen.append(f"{start + f - offset}:{v:02x}")
                            prev = v
                    h[name] = seen[-6:]
                e["history"] = h
            out.append(e)
        return out

    d0 = diff[first]
    spread_rows = np.flatnonzero((diff[first:] & ~d0).any(axis=1))
    spread = None
    if spread_rows.size:
        r = first + int(spread_rows[0])
        spread = {
            "first": start + r,
            "mame_frame": start + r - offset,
            "bytes": int(diff[r].sum()),
            "sample": sample(r, np.flatnonzero(diff[r] & ~d0)),
        }
    return {
        "first": start + first,
        "mame_frame": start + first - offset,
        "bytes": int(d0.sum()),
        "sample": sample(first, np.flatnonzero(d0), hist=True),
        "spread": spread,
        **info,
    }


def sync_pattern(c, m, n: int) -> dict:
    """One character a frame: "=" cabemu's RAM equals MAME's at the same frame, "<" or ">"
    MAME's one frame earlier or later, "{" or "}" two, "." none of these; and under it "c"
    where MAME's RAM changed since the frame before."""
    rows_m = [m[i].tobytes() for i in range(min(m.shape[0], n + 3))]
    eq, chg = [], []
    marks = {0: "=", -1: "<", 1: ">", -2: "{", 2: "}"}
    for j in range(min(n, c.shape[0], m.shape[0])):
        r = c[j].tobytes()
        k = next((d for d in (0, -1, 1, -2, 2) if 0 <= j + d < len(rows_m) and r == rows_m[j + d]), None)
        eq.append("." if k is None else marks[k])
        chg.append("c" if j and rows_m[j] != rows_m[j - 1] else " ")
    return {"match": "".join(eq), "mame_changed": "".join(chg)}


def calibrate_sample_line(
    game: str, rom_dir: Path, work: Path, quiet: RamDump, pos: int, mame_bin: Path, mame_docker: str | None,
    frames: int = 600, step: int = 4,
) -> dict:
    """Which scanline of MAME's frame cabemu's frame end corresponds to: MAME's RAM
    is read every `step` lines for `frames` frames, and for each line the frames
    whose RAM equals one of cabemu's nearby frames are counted."""
    run_mame_reference(game, rom_dir, work, frames, [], [], mame_bin, mame_docker,
                       warm_frames=PARITY_WARM, ram_dump=True, ram_point=f"scan:{step}")
    ram_txt = work / "ram.txt"
    if not ram_txt.exists():
        return {}
    ranges = [tuple(int(x, 16) for x in ln.split()) for ln in ram_txt.read_text().splitlines() if ln.strip()]
    per = sum(e - s + 1 for s, e in ranges)
    data = (work / "ram.bin").read_bytes()
    rec = per + 2
    by_line: dict[int, list[bytes]] = {}
    for k in range(len(data) // rec):
        line = int.from_bytes(data[k * rec:k * rec + 2], "little")
        by_line.setdefault(line, []).append(data[k * rec + 2:(k + 1) * rec])
    cab_frames = {quiet[j]: j for j in range(min(quiet.frames, frames + 60)) if len(set(quiet[j])) >= 4}
    scores = {}
    for line, recs in by_line.items():
        hits = 0
        for i, r in enumerate(recs):
            j = cab_frames.get(r[pos:pos + quiet.size])
            if j is not None and abs(j - i) <= 3:
                # count only frames where MAME's RAM changed since this line's last sample
                if i == 0 or recs[i - 1][pos:pos + quiet.size] != r[pos:pos + quiet.size]:
                    hits += 1
        scores[line] = hits
    best = max(scores.items(), key=lambda x: x[1])
    shutil.rmtree(work, ignore_errors=True)
    return {"line": best[0], "hits": best[1], "scores": dict(sorted(scores.items()))}


def run_sync_game(
    game: str, driver: str, rom_dir: str, out_dir: str, dev: str, mame_bin: str,
    mame_docker: str | None, attract_frames: int, play_frames: int, keep: bool = False,
    work_root: str | None = None,
) -> dict:
    """RAM lockstep of one game with MAME 0.289. Dumps go under `work_root` (a ramdisk), or
    the game's folder; with `keep` they stay."""
    game_out = Path(out_dir) / game
    if game_out.exists():
        shutil.rmtree(game_out)
    game_out.mkdir(parents=True)
    rom_path = Path(rom_dir) / f"{game}.zip"
    total = attract_frames + play_frames
    _, spans, _ = build_deep_schedule(total, False, attract=attract_frames)
    result: dict = {"game": game, "driver": driver, "attract_frames": attract_frames, "frames": total}
    work = (Path(work_root) / game) if work_root else game_out / "work"
    try:
        _, _, matched, mame_err = run_mame_reference(
            game, Path(rom_dir), work / "mame", total, spans, [], Path(mame_bin), mame_docker,
            warm_frames=PARITY_WARM, ram_dump=True,
        )
        result["mame_inputs_matched"] = matched
        ram_txt = work / "mame" / "ram.txt"
        if not ram_txt.exists():
            result["verdict"] = "MAME_FAILED"
            result["error"] = mame_err[-400:]
            return result
        ranges = [tuple(int(x, 16) for x in ln.split()) for ln in ram_txt.read_text().splitlines() if ln.strip()]
        per = sum(e - s + 1 for s, e in ranges)
        mame = RamDump((work / "mame" / "ram.bin").read_bytes(), per)
        result["mame_ram"] = [f"{s:#x}-{e:#x}" for s, e in ranges]

        def cab_run(cab_spans: list[dict], name: str) -> RamDump | None:
            dump = work / f"{name}.bin"
            (work / f"{name}.json").write_text(json.dumps(cab_spans) + "\n", encoding="utf-8")
            subprocess.run(
                [dev, "probe", "--frames", str(total), "--inputs-json", str(work / f"{name}.json"),
                 "--ram-dump", str(dump), str(rom_path)],
                capture_output=True, text=True, timeout=1800,
            )
            if not dump.exists() or dump.stat().st_size == 0:
                return None
            data = dump.read_bytes()
            return RamDump(data, len(data) // total)

        # Pass 1: no inputs at all, to find where the RAM sits and the sync point.
        quiet = cab_run([], "quiet")
        if quiet is None:
            result["verdict"] = "NO_RAM"
            return result
        result["cabemu_ram_bytes"] = quiet.size
        cmap = map_columns(quiet, mame, ranges)
        if cmap is None:
            result["verdict"] = "NOT_FOUND"
            return result
        cab_cols, mame_cols, swap, how = cmap
        import numpy as np

        mame_idx = np.arange(mame.size)[mame_cols]
        addrs = [_address_of(ranges, int(k)) for k in mame_idx]
        masked = sync_mask(game)
        if masked:
            cab_cols = np.arange(quiet.size)[cab_cols]
            mame_cols = mame_idx
            keep = [i for i, a in enumerate(addrs) if a not in masked]
            result["masked_bytes"] = len(addrs) - len(keep)
            cab_cols, mame_cols = cab_cols[keep], mame_cols[keep]
            addrs = [addrs[i] for i in keep]
        result["ram_map"] = how
        result["ram_address"] = f"{addrs[0]:#06x}"
        result["ram_compared_bytes"] = len(addrs)
        result["byteswap"] = bool(swap)
        m_all = _matrix(mame)[:, mame_cols]
        qc = _matrix(quiet, swap)[:, cab_cols]
        result["pattern"] = sync_pattern(qc, m_all, 600)
        sync = find_sync(qc, m_all, attract_frames)
        if sync is None:
            # Never in step: what differs where they agree most, at the same frame.
            frames = range(30, min(qc.shape[0], m_all.shape[0], attract_frames))
            if frames:
                eq = (qc[frames.start:frames.stop] == m_all[frames.start:frames.stop]).sum(axis=1)
                j = frames.start + int(eq.argmax())
                import numpy as np

                diffs = np.flatnonzero(qc[j] != m_all[j])
                result["closest"] = {
                    "frame": j, "equal": round(1 - len(diffs) / max(1, qc.shape[1]), 3), "bytes": int(len(diffs)),
                    "sample": [{"address": f"{addrs[int(k)]:#06x}", "cabemu": f"{int(qc[j][k]):02x}",
                                "mame": f"{int(m_all[j][k]):02x}"} for k in diffs[:12]],
                }
            result["verdict"] = "NO_SYNC"
            return result
        cj, mi = sync
        offset = cj - mi
        result["sync_cabemu"] = cj
        result["sync_mame"] = mi
        result["offset"] = offset
        # Attract mode: from the sync point to just before MAME's first input.
        attract = _divergence(qc, m_all, offset, cj, attract_frames + offset - 2, addrs)
        result["attract"] = attract

        # Pass 2: inputs at the same frames counted from sync. Which input lead keeps
        # the two together longest after the first input?
        # Lead 0 first; the others only when lead 0 parts within two seconds of the first input.
        best = None
        for lead in (0, 1, 2):
            if best is not None and not (attract_frames <= best[0] < attract_frames + 120):
                break
            run = cab_run(_shift_spans(spans, offset - lead), f"lead{lead}")
            if run is None:
                continue
            rc = _matrix(run, swap)[:, cab_cols]
            div = _divergence(rc, m_all, offset, cj, total + offset, addrs)
            parted = (div.get("spread") or {}).get("first") if div["first"] is not None else None
            key = parted if parted is not None else 10**9
            if best is None or key > best[0]:
                best = (key, lead, div)
        if best:
            result["input_lead"] = best[1]
            result["play"] = best[2]

        # The run with inputs covers the whole run, attract mode included, so it decides;
        # the run without inputs can only be compared up to MAME's first input.
        play = result.get("play") or {}
        play_first = (play.get("spread") or {}).get("mame_frame")
        if play.get("first") is not None and play_first is None:
            verdict = "CONTAINED"  # in step but for a few bytes that never spread
        elif play_first is None and play:
            verdict = "LOCKSTEP"
        elif play_first is not None and play_first < attract_frames:
            verdict = "ATTRACT_DIVERGES"
        elif play_first is not None:
            verdict = "PLAY_DIVERGES"
        else:
            verdict = "ATTRACT_DIVERGES" if attract.get("mame_frame") is not None else "LOCKSTEP"
        result["verdict"] = verdict
        return result
    except Exception as exc:  # noqa: BLE001 - one game must not stop the sweep
        result["verdict"] = "ERROR"
        result["error"] = f"{type(exc).__name__}: {exc}"[-400:]
        return result
    finally:
        if not keep:
            shutil.rmtree(work, ignore_errors=True)
        (game_out / "report.json").write_text(json.dumps(result, indent=2) + "\n", encoding="utf-8")


def cmd_sync(args: argparse.Namespace) -> int:
    dev = Path(args.cabemu_dev)
    mame_docker = args.mame_docker or os.environ.get("CABEMU_MAME_DOCKER") or None
    mame_bin = Path(args.mame_bin or os.environ.get("CABEMU_MAME_BIN") or "/usr/games/mame")
    runner, version = probe_mame_version(mame_bin, mame_docker)
    if version != args.expected_mame_version:
        print(f"error: MAME {version} ({runner}); sync needs {args.expected_mame_version}", file=sys.stderr)
        return 2
    catalog = json.loads(subprocess.run([str(dev), "catalog", "--json"], capture_output=True, text=True, check=True).stdout)
    driver_of = {e.get("shortname", e["id"]): e.get("driver", "unknown") for e in catalog}
    games: list[str] = list(args.games)
    if args.games_file:
        games += [ln.strip() for ln in Path(args.games_file).read_text().splitlines() if ln.strip() and not ln.startswith("#")]
    rom_dir = Path(args.rom_dir)
    games = [g for g in games if (rom_dir / f"{g}.zip").exists()]
    out_dir = Path(args.out)
    out_dir.mkdir(parents=True, exist_ok=True)
    commit = detect_cabemu_commit()
    print(f"sync: {len(games)} games, cabemu {commit}, MAME {version} ({runner}), {args.jobs} at a time", flush=True)
    results = []
    with concurrent.futures.ProcessPoolExecutor(max_workers=max(1, args.jobs)) as ex:
        futs = [
            ex.submit(run_sync_game, g, driver_of.get(g, "unknown"), str(rom_dir), str(out_dir), str(dev),
                      str(mame_bin), mame_docker, args.attract, args.play, args.keep,
                      args.work_dir or os.environ.get("CABEMU_WORK"))
            for g in games
        ]
        for n, fut in enumerate(concurrent.futures.as_completed(futs), 1):
            r = fut.result()
            results.append(r)
            a = r.get("attract") or {}
            pl = r.get("play") or {}
            print(f"[{n}/{len(games)}] {r['game']:<10} {r['driver']:<14} {r.get('verdict')} "
                  f"ram={r.get('ram_address')} sync={r.get('sync_mame')} offset={r.get('offset')} "
                  f"attract_diff={a.get('mame_frame')} blips={a.get('blips')} play_diff={pl.get('mame_frame')} "
                  f"parts={(pl.get('spread') or {}).get('mame_frame')} "
                  f"blips={pl.get('blips')} lead={r.get('input_lead')}",
                  flush=True)
    results.sort(key=lambda r: (r["driver"], r["game"]))
    (out_dir / "sync.json").write_text(json.dumps({"cabemu": commit, "mame": version, "games": results}, indent=2) + "\n", encoding="utf-8")
    cols = ["game", "driver", "verdict", "ram_address", "sync_mame", "offset", "attract_diff", "attract_bytes",
            "attract_blips", "attract_sample", "input_lead", "play_diff", "play_bytes", "play_blips", "play_sample",
            "parts", "parts_sample", "error"]
    with (out_dir / "sync.tsv").open("w", encoding="utf-8") as fh:
        fh.write("\t".join(cols) + "\n")
        for r in results:
            a = r.get("attract") or {}
            pl = r.get("play") or {}
            row = {
                **r,
                "attract_diff": a.get("mame_frame"), "attract_bytes": a.get("bytes"), "attract_blips": a.get("blips"),
                "play_blips": pl.get("blips"),
                "parts": (pl.get("spread") or {}).get("mame_frame"),
                "parts_sample": " ".join(f"{x['address']}:{x['cabemu']}/{x['mame']}" for x in ((pl.get("spread") or {}).get("sample") or [])[:6]),
                "attract_sample": " ".join(f"{x['address']}:{x['cabemu']}/{x['mame']}" for x in a.get("sample", [])[:6]),
                "play_diff": pl.get("mame_frame"), "play_bytes": pl.get("bytes"),
                "play_sample": " ".join(f"{x['address']}:{x['cabemu']}/{x['mame']}" for x in pl.get("sample", [])[:6]),
            }
            fh.write("\t".join(str(row.get(c, "") if row.get(c) is not None else "").replace("\t", " ").replace("\n", " ") for c in cols) + "\n")
    tally: dict[str, int] = {}
    for r in results:
        tally[r.get("verdict", "?")] = tally.get(r.get("verdict", "?"), 0) + 1
    print("verdicts:", ", ".join(f"{k} {v}" for k, v in sorted(tally.items(), key=lambda x: -x[1])))
    return 0


# ---------------------------------------------------------------------------
# Report: sync and parity results by board family
# ---------------------------------------------------------------------------

SYNC_GOOD = {"LOCKSTEP", "CONTAINED"}
NOT_COMPARED = {"MAME_FAILED", "NOT_FOUND", "ERROR", "CABEMU_FAILED", "ORIENTATION"}


def cmd_report(args: argparse.Namespace) -> int:
    """Groups `sync.json` and `parity.json` by board family, worst first."""
    sync = {}
    parity = {}
    if args.sync and Path(args.sync).exists():
        sync = {g["game"]: g for g in json.loads(Path(args.sync).read_text())["games"]}
    if args.parity and Path(args.parity).exists():
        parity = {g["game"]: g for g in json.loads(Path(args.parity).read_text())["games"]}
    games = sorted(set(sync) | set(parity))
    fams: dict[str, dict] = {}
    for g in games:
        s, p = sync.get(g, {}), parity.get(g, {})
        drv = s.get("driver") or p.get("driver") or "unknown"
        f = fams.setdefault(drv, {"games": 0, "in_step": 0, "parts": 0, "no_sync": 0, "not_compared": 0,
                                   "blank": 0, "picture_off": 0, "palette": 0, "sound_off": 0, "examples": {}})
        f["games"] += 1
        sv = s.get("verdict") or ""
        if sv in SYNC_GOOD:
            f["in_step"] += 1
        elif sv in NOT_COMPARED or (p.get("verdict") or "").split("+")[0] in NOT_COMPARED:
            f["not_compared"] += 1
            f["examples"].setdefault("not_compared", g)
        elif sv == "NO_SYNC":
            f["no_sync"] += 1
        elif sv:
            f["parts"] += 1
        pv = p.get("verdict") or ""
        base = pv.split("+")[0]
        if base == "BLANK":
            f["blank"] += 1
            f["examples"].setdefault("blank", g)
        elif base in ("PARTLY", "DIFFERENT"):
            f["picture_off"] += 1
            f["examples"].setdefault("picture_off", g)
        if "PALETTE" in pv:
            f["palette"] += 1
            f["examples"].setdefault("palette", g)
        if "AUDIO" in pv:
            f["sound_off"] += 1
            f["examples"].setdefault("sound_off", g)
    for f in fams.values():
        # What fixing the family could gain: games not in step, with blank and wrong pictures weighing most.
        f["score"] = (f["blank"] * 3 + f["picture_off"] * 2 + f["sound_off"] + f["palette"]
                      + (f["games"] - f["in_step"] - f["not_compared"]))
    order = sorted(fams.items(), key=lambda x: (-x[1]["score"], x[0]))
    cols = ["family", "games", "in_step", "parts", "no_sync", "not_compared", "blank", "picture_off",
            "palette", "sound_off", "score", "examples"]
    out = Path(args.out)
    with out.open("w", encoding="utf-8") as fh:
        fh.write("\t".join(cols) + "\n")
        for name, f in order:
            ex = " ".join(f"{k}:{v}" for k, v in f["examples"].items())
            fh.write("\t".join([name] + [str(f[c]) for c in cols[1:-1]] + [ex]) + "\n")
    tot = {c: sum(f[c] for f in fams.values()) for c in cols[1:-2]}
    print(f"{len(games)} games in {len(fams)} families: " + ", ".join(f"{k} {v}" for k, v in tot.items()))
    for name, f in order[: args.top]:
        print(f"{name:<24} {f['games']:>4} games  in step {f['in_step']:>3}  blank {f['blank']:>3}  "
              f"picture {f['picture_off']:>3}  sound {f['sound_off']:>3}  not compared {f['not_compared']:>3}  score {f['score']}")
    return 0


# ---------------------------------------------------------------------------
# Pure-Python unit tests (python3 tools/mame_audit.py self-test / unittest)
# ---------------------------------------------------------------------------


class TestMameAuditSignals(unittest.TestCase):
    def test_png_and_ppm_roundtrip_and_video_symptoms(self) -> None:
        w, h = 64, 48
        rgb = bytearray(w * h * 3)
        for y in range(h):
            for x in range(w):
                i = (y * w + x) * 3
                rgb[i] = 240 if x < w // 2 else 20
                rgb[i + 1] = (y * 255) // h
                rgb[i + 2] = 20 if x < w // 2 else 240
        img = (w, h, bytes(rgb))

        with tempfile.TemporaryDirectory() as tmp:
            p = Path(tmp)
            png_path = p / "ref.png"
            write_png(png_path, w, h, img[2])
            rw, rh, rrgb = read_png(png_path)
            self.assertEqual((rw, rh), (w, h))
            self.assertEqual(rrgb, img[2])

            ppm_path = p / "ref.ppm"
            ppm_path.write_bytes(f"P6\n{w} {h}\n255\n".encode("ascii") + img[2])
            pw, ph, prgb = read_ppm(ppm_path)
            self.assertEqual((pw, ph, prgb), img)

            # Identical frames -> zero MAE
            same = compare_images(img, img)
            self.assertEqual(same["mae"], 0.0)
            self.assertFalse(same["rb_swap_improves"])
            self.assertFalse(same["vflip_improves"])

            # Swapped R and B -> detected by rb_swap_improves
            swapped = bytearray(len(rgb))
            for i in range(0, len(rgb), 3):
                swapped[i] = rgb[i + 2]
                swapped[i + 1] = rgb[i + 1]
                swapped[i + 2] = rgb[i]
            swap_cmp = compare_images((w, h, bytes(swapped)), img)
            self.assertTrue(swap_cmp["rb_swap_improves"])

            # Vertically flipped image -> detected by vflip_improves
            flipped = bytearray(len(rgb))
            stride = w * 3
            for y in range(h):
                flipped[y * stride : (y + 1) * stride] = rgb[
                    (h - 1 - y) * stride : (h - y) * stride
                ]
            flip_cmp = compare_images((w, h, bytes(flipped)), img)
            self.assertTrue(flip_cmp["vflip_improves"])

            cmp_png = p / "compare.png"
            write_compare_png((w, h, bytes(swapped)), img, cmp_png, swap_cmp["diff_bbox_norm"])
            cw, ch, _ = read_png(cmp_png)
            self.assertEqual((cw, ch), (w * 3 + 8, h))

    def test_audio_delay_and_pitch_slowdown_detection(self) -> None:
        sr = 24000
        dur = 8.0
        n = int(sr * dur)
        attract_frames = 120  # 2.0s

        # Clean MAME reference: silent for 2.0s, then pulsed 1200 Hz tone modulated at 6 Hz
        m_l = [0.0] * n
        for i in range(int(2.1 * sr), n):
            t = i / sr
            env = 0.5 + 0.5 * math.sin(2.0 * math.pi * 6.0 * t)
            m_l[i] = 12000.0 * env * math.sin(2.0 * math.pi * 1200.0 * t)

        # Broken cabemu: delayed by +2.0s (starts at 4.1s), 4x slower pitch (300 Hz) & tempo (1.5 Hz)
        c_l = [0.0] * n
        for i in range(int(4.1 * sr), n):
            t = i / sr
            env = 0.5 + 0.5 * math.sin(2.0 * math.pi * 1.5 * t)
            c_l[i] = 12000.0 * env * math.sin(2.0 * math.pi * 300.0 * t)

        with tempfile.TemporaryDirectory() as tmp:
            p = Path(tmp)
            m_wav = p / "mame.wav"
            c_wav = p / "cabemu.wav"
            write_wav_stereo(m_wav, sr, m_l, m_l)
            write_wav_stereo(c_wav, sr, c_l, c_l)

            # Identical control -> zero symptoms
            clean_cmp = compare_audio(m_wav, m_wav, attract_frames)
            self.assertEqual(diagnose_symptoms(clean_cmp, {}), [])

            # Delayed & slowed signal -> triggers AUDIO_DELAYED, AUDIO_PITCH_SLOW, AUDIO_TEMPO_SLOW
            bad_cmp = compare_audio(c_wav, m_wav, attract_frames)
            syms = diagnose_symptoms(bad_cmp, {})
            joined = "\n".join(syms)
            self.assertIn("AUDIO_DELAYED", joined)
            self.assertIn("AUDIO_PITCH_SLOW", joined)
            self.assertIn("AUDIO_TEMPO_SLOW", joined)
            self.assertGreater(bad_cmp["diff"]["onset_delta_ms"], 1500.0)
            self.assertLess(bad_cmp["diff"]["centroid_ratio"], 0.35)

    def test_mame_version_parsing(self) -> None:
        self.assertEqual(parse_mame_version("0.276 (unknown)\n"), "0.276")
        self.assertEqual(parse_mame_version("0.289 (mame0289)\n"), "0.289")
        self.assertEqual(EXPECTED_MAME_VERSION, "0.289")


def build_parser() -> argparse.ArgumentParser:
    p = argparse.ArgumentParser(
        description="Two-tier agentic audio/video QA and closed-box MAME diff tool for cabemu."
    )
    sub = p.add_subparsers(dest="cmd", required=True)

    ps = sub.add_parser("smoke", help="Fast Tier 1 family sweep via cabemu-dev probe.")
    ps.add_argument("--rom-dir", required=True, help="Directory containing arcade ROM zips.")
    ps.add_argument("--out", default="/tmp/cabemu_smoke", help="Output directory for smoke reports.")
    ps.add_argument("--cabemu-dev", default=str(default_cabemu_dev()), help="Path to cabemu-dev binary.")
    ps.add_argument("--games", help="Comma-separated explicit shortnames (e.g. pacman,sf2ce,tmnt2).")
    ps.add_argument("--driver", help="Filter to a single driver_id.")
    ps.add_argument("--limit", type=int, default=0, help="Max number of games to probe.")
    ps.add_argument("--jobs", type=int, default=4, help="Parallel worker count.")
    ps.add_argument("--frames", type=int, default=900, help="Frames per probe run.")
    ps.add_argument("--shots", help="Optional directory to save title + gameplay PNGs.")

    pd = sub.add_parser("deep", help="Deep Tier 2 closed-box MAME reference diff.")
    pd.add_argument("--rom-dir", required=True, help="Directory containing arcade ROM zips.")
    pd.add_argument("--out", required=True, help="Output directory for deep audit reports.")
    pd.add_argument("--cabemu-dev", default=str(default_cabemu_dev()), help="Path to cabemu-dev binary.")
    pd.add_argument(
        "--mame-bin",
        "--mame",
        dest="mame_bin",
        default=None,
        help="Path to local MAME binary (default: $CABEMU_MAME_BIN or /usr/games/mame).",
    )
    pd.add_argument(
        "--mame-docker",
        default=None,
        help="Docker image with pinned MAME (default: $CABEMU_MAME_DOCKER, e.g. cabemu-mame-ref:0.289).",
    )
    pd.add_argument(
        "--expected-mame-version",
        default=EXPECTED_MAME_VERSION,
        help=f"Expected pinned MAME reference version (default: {EXPECTED_MAME_VERSION}).",
    )
    pd.add_argument(
        "--strict-mame-version",
        action="store_true",
        help="Fail fast if detected MAME version does not match --expected-mame-version.",
    )
    pd.add_argument("--frames", type=int, default=1200, help="Total frames to step (default 1200 = 20s).")
    pd.add_argument("--fast-boot", action="store_true", help="Enable fast_boot in cabemu-dev.")
    pd.add_argument("games", nargs="+", help="One or more game shortnames (e.g. tmnt2 sf2ce).")

    pp = sub.add_parser("parity", help="Frame-by-frame comparison with MAME from power on.")
    pp.add_argument("--rom-dir", required=True, help="Directory containing arcade ROM zips.")
    pp.add_argument("--out", required=True, help="Output directory for parity reports.")
    pp.add_argument("--cabemu-dev", default=str(default_cabemu_dev()), help="Path to cabemu-dev binary.")
    pp.add_argument("--mame-bin", "--mame", dest="mame_bin", default=None, help="Path to local MAME binary.")
    pp.add_argument("--mame-docker", default=None, help="Docker image with pinned MAME (or $CABEMU_MAME_DOCKER).")
    pp.add_argument("--expected-mame-version", default=EXPECTED_MAME_VERSION, help="Required MAME version.")
    pp.add_argument("--attract", type=int, default=1800, help="Frames run untouched from power on (default 1800).")
    pp.add_argument("--play", type=int, default=1800, help="Frames of coin, start and play after that (default 1800).")
    pp.add_argument("--sync", help="sync.json from `sync`: each game's frame offset and input lead.")
    pp.add_argument("--work-dir", help="Where working files go (a ramdisk; default $CABEMU_WORK or OUT/work).")
    pp.add_argument("--jobs", type=int, default=8, help="Games compared at a time.")
    pp.add_argument("--games-file", help="File with one shortname per line.")
    pp.add_argument("games", nargs="*", help="Game shortnames.")

    sy = sub.add_parser("sync", help="RAM lockstep with MAME from the first frame both agree on.")
    sy.add_argument("--rom-dir", required=True, help="Directory containing arcade ROM zips.")
    sy.add_argument("--out", required=True, help="Output directory for sync reports.")
    sy.add_argument("--cabemu-dev", default=str(default_cabemu_dev()), help="Path to cabemu-dev binary.")
    sy.add_argument("--mame-bin", "--mame", dest="mame_bin", default=None, help="Path to local MAME binary.")
    sy.add_argument("--mame-docker", default=None, help="Docker image with pinned MAME (or $CABEMU_MAME_DOCKER).")
    sy.add_argument("--expected-mame-version", default=EXPECTED_MAME_VERSION, help="Required MAME version.")
    sy.add_argument("--attract", type=int, default=1800, help="Frames run untouched from power on (default 1800).")
    sy.add_argument("--play", type=int, default=1800, help="Frames of coin, start and play after that (default 1800).")
    sy.add_argument("--jobs", type=int, default=8, help="Games at a time.")
    sy.add_argument("--keep", action="store_true", help="Keep the RAM dumps.")
    sy.add_argument("--work-dir", help="Where the RAM dumps go (a ramdisk; default $CABEMU_WORK or each game's folder).")
    sy.add_argument("--games-file", help="File with one shortname per line.")
    sy.add_argument("games", nargs="*", help="Game shortnames.")

    rp = sub.add_parser("report", help="Sync and parity results by board family, worst first.")
    rp.add_argument("--sync", help="sync.json from `sync`.")
    rp.add_argument("--parity", help="parity.json from `parity`.")
    rp.add_argument("--out", required=True, help="TSV to write.")
    rp.add_argument("--top", type=int, default=30, help="Families to print.")

    sub.add_parser("self-test", help="Run pure-Python signal and image unit tests.")
    return p


def main(argv: list[str] | None = None) -> int:
    parser = build_parser()
    args = parser.parse_args(argv)
    if args.cmd == "smoke":
        return cmd_smoke(args)
    if args.cmd == "deep":
        return cmd_deep(args)
    if args.cmd == "parity":
        return cmd_parity(args)
    if args.cmd == "sync":
        return cmd_sync(args)
    if args.cmd == "report":
        return cmd_report(args)
    if args.cmd == "self-test":
        suite = unittest.defaultTestLoader.loadTestsFromTestCase(TestMameAuditSignals)
        res = unittest.TextTestRunner(verbosity=2).run(suite)
        return 0 if res.wasSuccessful() else 1
    return 2


if __name__ == "__main__":
    sys.exit(main())
