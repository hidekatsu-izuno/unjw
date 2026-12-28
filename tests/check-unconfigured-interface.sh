#!/usr/bin/env bash
# A fresh Linux network namespace has a loopback device without IP addresses.
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ $(uname) != Linux ]] || ! unshare --user --map-root-user --net true 2>/dev/null; then
    echo 'SKIP requires Linux user and network namespaces'
    exit 0
fi
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cat >"$work/NoAddress.java" <<'JAVA'
import java.net.*;
import java.util.*;
public class NoAddress {
    public static void main(String[] args) throws Exception {
        NetworkInterface net = NetworkInterface.getByName("lo");
        if (net == null || net.getIndex() <= 0 || net.getInetAddresses().hasMoreElements()
                || !net.getInterfaceAddresses().isEmpty()) throw new AssertionError("lo");
        Enumeration<NetworkInterface> all = NetworkInterface.getNetworkInterfaces();
        while (all.hasMoreElements()) {
            if ("lo".equals(all.nextElement().getName())) return;
        }
        throw new AssertionError("missing from enumeration");
    }
}
JAVA
javac --release 8 -Xlint:-options -d "$work" "$work/NoAddress.java"
jar cfe "$work/NoAddress.jar" NoAddress -C "$work" NoAddress.class
unshare --user --map-root-user --net "${UNJW_CLI:-target/debug/unjw}" run --java-version 25 --allow-dir "" "$work/NoAddress.jar"
