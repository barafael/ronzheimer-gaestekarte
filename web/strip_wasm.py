#!/usr/bin/env python3
"""Entfernt die Custom-Sections `name` und `producers` aus einer .wasm-Datei, byte-genau.

    python3 strip_wasm.py crates/rzapp/dist/rzworker_bg.wasm

Alle anderen Sektionen bleiben unverändert (kein Neu-Kodieren wie bei wasm-opt, das mit
--all-features Importe in Formaten neuerer Proposals schreibt, die Browser ablehnen).
"""
import sys

DROP = {b"name", b"producers"}


def uleb(buf, i):
    result = shift = 0
    while True:
        b = buf[i]
        i += 1
        result |= (b & 0x7F) << shift
        if not b & 0x80:
            return result, i
        shift += 7


def strip(data):
    if data[:8] != b"\0asm\x01\0\0\0":
        raise ValueError("keine WebAssembly-1-Datei")
    out = bytearray(data[:8])
    i = 8
    while i < len(data):
        start = i
        sid = data[i]
        size, body = uleb(data, i + 1)
        end = body + size
        if sid == 0:
            nlen, n = uleb(data, body)
            if data[n:n + nlen] in DROP:
                i = end
                continue
        out += data[start:end]
        i = end
    return bytes(out)


if __name__ == "__main__":
    for path in sys.argv[1:]:
        data = open(path, "rb").read()
        new = strip(data)
        open(path, "wb").write(new)
        print(f"{path}: {len(data) // 1024} KiB -> {len(new) // 1024} KiB")
