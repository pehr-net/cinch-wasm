"""Writes the two long route cases into conformance/routes/.

    python3 conformance/long_cases.py

many-functions.wasm has 250,000 functions that do nothing, 4 bytes each; long-body.wasm has one
function of a million `nop`, a byte each. They are the format's smallest items, so a reader that
keeps stack for every item fails on them. wasmparser gives their answer (conformance/judge, section
`long`).
"""
import pathlib


def leb(n):
    out = bytearray()
    while n > 127:
        out.append(n & 127 | 128)
        n >>= 7
    return bytes([*out, n])


def section(number, body):
    return bytes([number]) + leb(len(body)) + body


def module(functions, body):
    """`functions` functions of type [] -> [], each with the instructions `body`."""
    code = b'\0' + body + b'\x0b'                                # no locals; end
    return (b'\0asm\1\0\0\0' + section(1, b'\1\x60\0\0') + section(3, leb(functions) + bytes(functions))
            + section(10, leb(functions) + (leb(len(code)) + code) * functions))


if __name__ == '__main__':
    routes = pathlib.Path(__file__).parent / 'routes'
    for name, made in {'many-functions': module(250_000, b''), 'long-body': module(1, b'\1' * 1_000_000)}.items():
        (routes / f'{name}.wasm').write_bytes(made)
        print(name, len(made), 'bytes')
