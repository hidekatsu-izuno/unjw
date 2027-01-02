"""Use native paths on all runners, including Windows (no MSYS path rewriting)."""
import os
from pathlib import Path
import subprocess
import tempfile

default_cli = "target/debug/unjw.exe" if os.name == "nt" else "target/debug/unjw"
cli = Path(os.environ.get("UNJW_CLI") or default_cli).resolve()
source = Path("tests/fixtures/Pkcs12StoreProbe.java").resolve()


def run(*command):
    return subprocess.run(command, cwd=root, check=True, stdout=subprocess.PIPE,
                          text=True, timeout=240).stdout


with tempfile.TemporaryDirectory() as directory:
    root = Path(directory)
    stores = root / "stores"
    stores.mkdir()
    (root / "classes").mkdir()
    run("javac", "--release", "25", "-d", "classes", source)
    run("keytool", "-genkeypair", "-keyalg", "EC", "-groupname", "secp256r1",
        "-alias", "original", "-dname", "CN=Test", "-validity", "2",
        "-storetype", "PKCS12", "-keystore", "classes/fixture.p12", "-storepass", "fixturepass")
    run("jar", "cfe", "probe.jar", "Pkcs12StoreProbe", "-C", "classes", ".")
    run(cli, "wasm", "--java-version", "25", "probe.jar", "-o", "probe.wasm")
    for mode in ("normal", "empty"):
        for operation in ("write", "read"):
            reference, guest = ("java", "guest") if operation == "write" else ("guest", "java")
            expected = run("java", "-jar", "probe.jar", operation, stores / f"{reference}.p12", mode)
            actual = run(cli, "run", "--allow-dir", f"{stores}::/stores", "probe.wasm", "--",
                         operation, f"/stores/{guest}.p12", mode)
            if expected != actual:
                raise AssertionError((mode, operation, expected, actual))
        print("PKCS12 round trip passed", mode)
