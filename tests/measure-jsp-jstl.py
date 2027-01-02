"""Isolate the XML dependencies in a JSTL 3.0.1 WAR for size measurements.

Run through tools/low-load with the WAR as the argument. The altered WARs
are diagnostic inputs only. They cannot stand in for the deployment.
"""
import io
from pathlib import Path
import subprocess
import sys
import tempfile
from zipfile import ZipFile, ZIP_DEFLATED

CLI = Path(__file__).resolve().parents[1] / "target/debug/unjw"
SHADED = "org/eclipse/tags/shaded/"
BRIDGES = {"org/apache/taglibs/standard/tag/common/xml/" + name + ".class"
           for name in ("JSTLXPathImpl", "JSTLXPathFactory")}


def rewrite(source, target, library, drop_deps, drop_bridges):
    with ZipFile(source) as war, ZipFile(target, "w") as output:
        for entry in war.infolist():
            data = war.read(entry)
            if entry.filename == library:
                buf = io.BytesIO()
                with ZipFile(io.BytesIO(data)) as jar, ZipFile(buf, "w") as kept:
                    for item in jar.infolist():
                        name = item.filename
                        if drop_deps and name.startswith(SHADED) and name.endswith(".class"):
                            continue
                        if drop_bridges and name in BRIDGES:
                            continue
                        kept.writestr(item, jar.read(item))
                data = buf.getvalue()
            output.writestr(entry, data)


def measure(war, temp):
    with ZipFile(war) as app:
        library, = [name for name in app.namelist()
                    if name.startswith("WEB-INF/lib/") and name.endswith("jstl-3.0.1.jar")]
        with ZipFile(io.BytesIO(app.read(library))) as jar:
            if not BRIDGES.issubset(jar.namelist()):
                raise ValueError("JSTL XPath implementations missing")
            deps = [f for f in jar.infolist()
                    if f.filename.startswith(SHADED) and f.filename.endswith(".class")]
            if not deps:
                raise ValueError("JSTL shaded dependencies missing")
            print("shaded classes", len(deps), "compressed bytes", sum(f.compress_size for f in deps))
    wasm = temp / "app.wasm"
    print("variant WAR Wasm ZIP", flush=True)
    for name, deps, bridges in (("original", False, False), ("no-bridges", False, True),
                                ("no-deps", True, False), ("neither", True, True)):
        source = war
        if deps or bridges:
            source = temp / "app.war"
            rewrite(war, source, library, deps, bridges)
        subprocess.run([CLI, "wasm", "--java-version", "25", source, "-o", wasm], check=True)
        with ZipFile(temp / "app.zip", "w", ZIP_DEFLATED) as archive:
            archive.write(wasm, "app.wasm")
        print(name, source.stat().st_size, wasm.stat().st_size, (temp / "app.zip").stat().st_size, flush=True)


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as work:
        measure(Path(sys.argv[1]), Path(work))
