"""Check the number of bundled configuration blocks in a CLI or Wasm."""
import mmap
from pathlib import Path
import sys


def check_blocks(path, expected, *, report=False):
    # Distinguish a true pre-bundle executable from a renamed recent binary.
    with path.open("rb") as stream, mmap.mmap(stream.fileno(), 0, access=mmap.ACCESS_READ) as data:
        for name in ("logging", "net", "jaxp"):
            block = Path("src/runtime_data/configuration", name + ".properties.lz4").read_bytes()
            pos = data.find(block)
            if (pos >= 0) != expected or (pos >= 0 and data.find(block, pos + 1) >= 0):
                raise ValueError(f"{path} expected {int(expected)} copies of {name}")
            if report:
                print(f"PASS {path.name} {name} {len(block)} bytes x {int(expected)}")


if __name__ == "__main__":
    cli, wasm = sys.argv[1:]
    check_blocks(Path(cli), True, report=True)
    check_blocks(Path(wasm), False, report=True)
