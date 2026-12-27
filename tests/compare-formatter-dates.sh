#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cli=${UNJW_CLI:-target/debug/unjw}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cat > "$work/FormatDates.java" <<'EOF'
import java.util.*;
import java.util.logging.*;

public class FormatDates {
    static class CountingDate extends Date {
        int calls;
        public long getTime() { calls++; return 123L; }
    }

    public static void main(String[] args) {
        Locale.setDefault(Locale.US);
        StringBuilder pattern = new StringBuilder();
        for (char c : "HIklMSLNpzZsQBbhAaCYyjmdeRTrDFc".toCharArray())
            pattern.append("%1$t").append(c).append('|');
        pattern.append("%1$TB|%1$Tp|%1$-12tA|%1$10tF");
        for (Locale locale : new Locale[]{Locale.US, Locale.JAPAN, Locale.FRANCE}) {
            for (long ms : new long[]{0, -1, 951829323456L, 1719831600000L}) {
                String text = String.format(locale, pattern.toString(), new Date(ms));
                if (!text.equals(String.format(locale, pattern.toString(), ms)))
                    throw new AssertionError("Date and long");
                System.out.println(text);
            }
        }
        CountingDate d = new CountingDate();
        System.out.println(String.format("%tQ / %<tL / %<b", d) + " calls=" + d.calls);
        System.out.println(String.format("%tb / %<tY", (Object)null));
        try { String.format("%tb", 1); } catch (IllegalFormatConversionException e) {
            System.out.println(e.getMessage());
        }
        LogRecord r = new LogRecord(Level.INFO, "message");
        r.setMillis(0L);
        r.setSourceClassName("demo.Source");
        r.setSourceMethodName("run");
        System.out.print(new SimpleFormatter().format(r));
    }
}
EOF
javac --release 8 -Xlint:-options -d "$work" "$work/FormatDates.java"
jar cfe "$work/app.jar" FormatDates -C "$work" FormatDates.class -C "$work" 'FormatDates$CountingDate.class'
for version in "${@:-25}"; do
    java=${UNJW_REFERENCE_JAVA:-java}
    if [[ -z ${UNJW_REFERENCE_JAVA:-} && -x "$HOME/.local/share/mise/installs/java/$version/bin/java" ]]; then
        java="$HOME/.local/share/mise/installs/java/$version/bin/java"
    fi
    actual=$("$java" -XshowSettings:properties -version 2>&1 | awk '/java.specification.version =/ {print $3}')
    if [[ ${actual#1.} != "$version" ]]; then
        echo "Expected reference Java $version, found $actual ($java)" >&2
        exit 1
    fi
    "$cli" wasm --java-version "$version" "$work/app.jar" -o "$work/app.wasm"
    for zone in UTC America/New_York; do
        "$java" -Duser.timezone="$zone" -jar "$work/app.jar" > "$work/expected"
        "$cli" run --allow-dir "" -Duser.timezone="$zone" "$work/app.wasm" > "$work/out"
        diff -u "$work/expected" "$work/out"
        echo "PASS Formatter Date/long and SimpleFormatter Java $version $zone"
    done
done
