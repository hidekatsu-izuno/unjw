// SPDX-License-Identifier: Apache-2.0
package others;

import java.nio.file.*;
import java.util.*;

final class DesktopProbe {
    private DesktopProbe() {}

    // Use a fresh VM for settings cached by AWT and for global font preference changes.
    static void run(Class<?> entry, Path dir, boolean headless) throws Exception {
        boolean xvfb = !headless && Files.isExecutable(Path.of("/usr/bin/xvfb-run"));
        IsolatedProbe.run(entry, dir, xvfb ? List.of("/usr/bin/xvfb-run", "-a") : List.of(),
                List.of("-Djava.awt.headless=" + headless,
                        "--add-opens=java.desktop/java.awt.font=ALL-UNNAMED",
                        "--add-opens=java.desktop/java.awt.color=ALL-UNNAMED"));
    }
}
