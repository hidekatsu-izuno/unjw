#!/usr/bin/env bash
# OpenJDK validates geometry, API behavior and the rendered pages. Only the
# unjw run submits jobs, always to the temporary local IPP fixture.
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
for probe in AwtPrintProbe AwtRasterProbe; do
    javac --release 8 -Xlint:-options -d "$work/classes" "tests/fixtures/$probe.java"
    jar cfe "$work/$probe.jar" "$probe" -C "$work/classes" "$probe.class"
    "$cli" compile --java-version "${UNJW_JAVA_VERSION:-25}" "$work/$probe.jar" -o "$work/$probe.wasm"
done
java -Djava.awt.headless=true -jar "$work/AwtPrintProbe.jar" >"$work/expected"
"$cli" run "$work/AwtPrintProbe.wasm" >"$work/actual"
diff -u "$work/expected" "$work/actual"
echo "PASS AwtPrintProbe"
python3 tests/fixtures/ipp_server.py --output "$work/jobs" -- "$cli" run "$work/AwtRasterProbe.wasm"
cat >"$work/Check.java" <<'JAVA'
import java.io.File;
import javax.imageio.ImageIO;
class Check {
    public static void main(String[] args) throws Exception {
        for (int i = 1; i <= 2; i++) {
            var im = ImageIO.read(new File(args[0], i + ".bin"));
            if (im.getWidth() != (i == 1 ? 40 : 30) || im.getHeight() != (i == 1 ? 30 : 40)
                    || im.getRGB(6, 7) != 0xffff0000 || im.getRGB(0, 0) != 0xffffffff)
                throw new AssertionError("page " + i);
            int left = i == 1 ? 2 : 5, top = i == 1 ? 3 : 2;
            int right = i == 1 ? 36 : 27, bottom = i == 1 ? 25 : 36;
            for (int y = 0; y < im.getHeight(); y++) {
                for (int x = 0; x < im.getWidth(); x++) {
                    boolean margin = x < left || x >= right || y < top || y >= bottom;
                    if ((im.getRGB(x, y) == 0xffffffff) != margin)
                        throw new AssertionError("page " + i + " at " + x + "," + y);
                }
            }
        }
        String attributes = new String(java.nio.file.Files.readAllBytes(new File(args[0], "2.ipp").toPath()),
                java.nio.charset.StandardCharsets.ISO_8859_1);
        if (!attributes.contains("copies\000\004\000\000\000\002") || !attributes.contains("custom-title"))
            throw new AssertionError("missing job attributes");
        if (new File(args[0], "3.bin").exists()) throw new AssertionError("unexpected page");
    }
}
JAVA
javac -d "$work" "$work/Check.java"
java -Djava.awt.headless=true -cp "$work" Check "$work/jobs"
echo "PASS AwtRasterProbe"
