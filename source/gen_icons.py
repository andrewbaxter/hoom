#!/usr/bin/env python3
import os
import struct
import zlib

def png(width, height, rgba_rows):
    def chunk(tag, data):
        c = struct.pack(">I", len(data)) + tag + data
        return c + struct.pack(">I", zlib.crc32(tag + data) & 0xFFFFFFFF)

    raw = b"".join(b"\x00" + bytes(row) for row in rgba_rows)
    return (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0))
        + chunk(b"IDAT", zlib.compress(raw, 9))
        + chunk(b"IEND", b"")
    )

def icon(size):
    bg = (40, 90, 190)
    fg = (255, 255, 255)
    c = (size - 1) / 2
    r_outer = size / 2
    r_inner = size / 5
    rows = []
    for y in range(size):
        row = []
        for x in range(size):
            cov_outer = 0
            cov_inner = 0
            for sy in range(4):
                for sx in range(4):
                    px = x + (sx + 0.5) / 4 - 0.5
                    py = y + (sy + 0.5) / 4 - 0.5
                    d2 = (px - c) ** 2 + (py - c) ** 2
                    if d2 <= r_outer**2:
                        cov_outer += 1
                    if d2 <= r_inner**2 or (
                        abs(px - c) <= r_inner * 0.55 and c <= py <= c + r_outer * 0.6
                    ):
                        cov_inner += 1
            a_outer = cov_outer / 16
            a_inner = cov_inner / 16
            r = bg[0] * (1 - a_inner) + fg[0] * a_inner
            g = bg[1] * (1 - a_inner) + fg[1] * a_inner
            b = bg[2] * (1 - a_inner) + fg[2] * a_inner
            row += [int(r), int(g), int(b), int(255 * a_outer)]
        rows.append(row)
    return png(size, size, rows)

def main():
    out_dir = os.path.join(os.path.dirname(os.path.abspath(__file__)), "generated", "icons")
    os.makedirs(out_dir, exist_ok=True)
    for size in [16, 32, 48, 128]:
        path = os.path.join(out_dir, f"icon{size}.png")
        with open(path, "wb") as f:
            f.write(icon(size))
        print(f"Wrote {path}")

if __name__ == "__main__":
    main()
