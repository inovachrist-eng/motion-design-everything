"""Cuts the icons the window uses out of the whole Lucide font (ISC): python scripts/icones.py lucide.ttf icones.ttf
The codes are read in the Rust sources: a new icon is a new constant in crates/ms-style/src/style.rs, then this script."""
import pathlib
import re
import struct
import sys

root = pathlib.Path(__file__).resolve().parent.parent / "crates"
codes = sorted({int(c, 16) for f in root.glob("ms-*/src/**/*.rs") for c in re.findall(r"\\u\{(e[0-9a-f]{3})\}", f.read_text("utf8"))})
data = pathlib.Path(sys.argv[1]).read_bytes()
count = struct.unpack(">H", data[4:6])[0]
tables = {data[p:p + 4].decode(): data[o:o + n] for p in range(12, 12 + 16 * count, 16) for o, n in [struct.unpack(">II", data[p + 8:p + 16])]}


def glyph_of(code):
    cmap = tables["cmap"]
    for i in range(struct.unpack(">H", cmap[2:4])[0]):
        at = struct.unpack(">I", cmap[8 + 8 * i:12 + 8 * i])[0]
        kind = struct.unpack(">H", cmap[at:at + 2])[0]
        if kind == 12:
            for g in range(struct.unpack(">I", cmap[at + 12:at + 16])[0]):
                a, b, first = struct.unpack(">III", cmap[at + 16 + 12 * g:at + 28 + 12 * g])
                if a <= code <= b:
                    return first + code - a
        if kind == 4:
            n = struct.unpack(">H", cmap[at + 6:at + 8])[0] // 2
            ends, starts, deltas, offsets = (struct.unpack(f">{n}H", cmap[at + 14 + 2 * n * k + (2 if k else 0):][:2 * n]) for k in range(4))
            for s in range(n):
                if starts[s] <= code <= ends[s]:
                    if not offsets[s]:
                        return (code + deltas[s]) & 0xFFFF
                    p = at + 16 + 6 * n + 2 * s + offsets[s] + 2 * (code - starts[s])
                    return (struct.unpack(">H", cmap[p:p + 2])[0] + deltas[s]) & 0xFFFF
    raise SystemExit(f"no icon U+{code:04X}")


long = struct.unpack(">h", tables["head"][50:52])[0]
total = struct.unpack(">H", tables["maxp"][4:6])[0]
loca = struct.unpack(f">{total + 1}I", tables["loca"]) if long else [2 * v for v in struct.unpack(f">{total + 1}H", tables["loca"])]
wide = struct.unpack(">H", tables["hhea"][34:36])[0]
advance = lambda g: tables["hmtx"][4 * g:4 * g + 4] if g < wide else tables["hmtx"][4 * wide - 4:4 * wide - 2] + tables["hmtx"][4 * wide + 2 * (g - wide):][:2]
kept = [0] + [glyph_of(c) for c in codes]
glyf, places, widths = b"", [0], b""
for g in kept:
    shape = tables["glyf"][loca[g]:loca[g + 1]]
    assert not shape or struct.unpack(">h", shape[:2])[0] >= 0, "an icon made of others: not handled"
    glyf += shape + b"\0" * (-len(shape) % 4)
    places.append(len(glyf))
    widths += advance(g)
n = len(codes)
groups = b"".join(struct.pack(">III", c, c, i + 1) for i, c in enumerate(codes))
new = {
    **{k: tables[k] for k in ("OS/2", "name") if k in tables},
    "cmap": struct.pack(">HHHHI", 0, 1, 3, 10, 12) + struct.pack(">HHIII", 12, 0, 16 + 12 * n, 0, n) + groups,
    "glyf": glyf, "loca": struct.pack(f">{len(places)}I", *places), "hmtx": widths,
    "head": tables["head"][:8] + b"\0" * 4 + tables["head"][12:50] + struct.pack(">h", 1) + tables["head"][52:],
    "hhea": tables["hhea"][:34] + struct.pack(">H", len(kept)), "maxp": tables["maxp"][:4] + struct.pack(">H", len(kept)) + tables["maxp"][6:],
    "post": struct.pack(">I", 0x30000) + tables["post"][4:32],
}
total_of = lambda b: sum(struct.unpack(f">{(len(b) + 3) // 4}I", b + b"\0" * (-len(b) % 4))) & 0xFFFFFFFF
power = max(p for p in range(8) if 2 ** p <= len(new))
head, body, at = struct.pack(">IHHHH", 0x10000, len(new), 16 * 2 ** power, power, 16 * (len(new) - 2 ** power)), b"", 12 + 16 * len(new)
for tag in sorted(new):
    head += tag.encode() + struct.pack(">III", total_of(new[tag]), at + len(body), len(new[tag]))
    body += new[tag] + b"\0" * (-len(new[tag]) % 4)
out = head + body
place = at + sum(len(new[t]) + -len(new[t]) % 4 for t in sorted(new) if t < "head")
out = out[:place + 8] + struct.pack(">I", (0xB1B0AFBA - total_of(out)) & 0xFFFFFFFF) + out[place + 12:]
pathlib.Path(sys.argv[2]).write_bytes(out)
print(f"{n} icons, {len(out)} bytes")
