"""Exercise native profile resolution without giving the guest a filesystem mount."""
import argparse
import os
from pathlib import Path
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]


def check(cli, work, version):
    base = work / version
    wasm = base / "app.wasm"
    base.mkdir()
    env = os.environ.copy()
    home = base / "home プロファイル"
    xdg = base / "xdg root 設定"
    roaming = base / "roaming profile 設定"
    apple = home / "Library/Application Support"
    fallback = home / ".config"
    env.update(HOME=str(home), APPDATA=str(roaming), XDG_CONFIG_HOME=str(xdg))
    profile = roaming if os.name == "nt" else apple if sys.platform == "darwin" else xdg
    directory = "lib" if version == "8" else "conf"
    subprocess.run([cli, "wasm", "--java-version", version, work / "probe.jar", "-o", wasm],
                   cwd=base, env=env, check=True, timeout=90)

    def probe(root, *options, environment=env):
        return subprocess.check_output(
            [cli, "run", "--allow-dir", "", *options, wasm, "--", directory, root, "check-home"],
            cwd=base, env=environment, text=True, timeout=90).splitlines()

    default = probe(profile / "unjw")
    if default[:2] != ["null", "direct"] or len(default) != 3 or (profile / "unjw").exists():
        raise AssertionError((version, "defaults", default))
    for parent in (roaming, apple, xdg, fallback):
        folder = parent / "unjw" / directory
        folder.mkdir(parents=True)
        marker = "user" if parent == profile else "fallback" if parent == fallback else "wrong"
        for name, value in (("logging", "custom=" + marker),
                            ("net", "http.proxyHost=" + marker + ".invalid"),
                            ("jaxp", "javax.xml.accessExternalStylesheet=file")):
            (folder / (name + ".properties")).write_text(value + "\n", encoding="ascii")
    actual = probe(profile / "unjw")
    if actual != ["user", "user.invalid", "file"]:
        raise AssertionError((version, "user", actual))
    if probe("/explicit", "-Djava.home=/explicit") != default:
        raise AssertionError("explicit home read native profile")
    # A file removed between process launches must only reset that API.
    # A different Java release directory must never become a fallback.
    other = profile / "unjw" / ("conf" if directory == "lib" else "lib")
    other.mkdir()
    (other / "logging.properties").write_text("custom=wrong-version\n", encoding="ascii")
    (profile / "unjw" / directory / "logging.properties").unlink()
    if probe(profile / "unjw") != [default[0], *actual[1:]]:
        raise AssertionError("removed property did not fall back to its bundled value")

    if profile == xdg:
        for value in ("relative", ""):
            if probe(fallback / "unjw", environment=dict(env, XDG_CONFIG_HOME=value)) != [
                    "fallback", "fallback.invalid", "file"]:
                raise AssertionError("invalid XDG_CONFIG_HOME did not fall back to HOME")

    # Keep alternate profiles populated so an OS-specific fallback error
    # cannot pass just because the wrong directory happens to be empty.
    keys = ("APPDATA",) if os.name == "nt" else ("HOME",) if profile == apple else ("HOME", "XDG_CONFIG_HOME")
    for value in (None, "relative"):
        invalid = env.copy()
        for key in keys:
            if value is None:
                invalid.pop(key, None)
            else:
                invalid[key] = value
        if probe("", environment=invalid) != default:
            raise AssertionError((version, "unexpected fallback profile", keys, value))
    print(f"PASS {sys.platform} Java {version} native configuration", flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cli", type=Path, default=ROOT / "target/debug" /
                        ("unjw.exe" if os.name == "nt" else "unjw"))
    parser.add_argument("versions", nargs="*", default=["8", "11", "17", "21", "25"])
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp).resolve()
        subprocess.run(["javac", "-source", "8", "-target", "8", "-Xlint:-options", "-d", work,
                        ROOT / "tests/fixtures/UserConfigurationProbe.java"], check=True)
        subprocess.run(["jar", "cfe", "probe.jar", "UserConfigurationProbe", "UserConfigurationProbe.class"],
                       cwd=work, check=True)
        for version in args.versions:
            if version not in ("8", "11", "17", "21", "25"):
                parser.error("unsupported version")
            check(args.cli.resolve(), work, version)


if __name__ == "__main__":
    main()
