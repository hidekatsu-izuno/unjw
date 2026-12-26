# JDK configuration defaults

These files contain the effective properties from Linux OpenJDK distributions.
They are generated data under the project's [GPL version 2 with the Classpath
Exception](../../../LICENSE). The distribution's license and notices are in
`LICENSE` and `NOTICE` for Temurin 8 and in the module directories under
`legal/` for later releases.

| Bit | Distribution | Source directory relative to java.home |
| --- | --- | --- |
| 0 | Temurin 8u514 | lib |
| 1 | Temurin 11.0.33.1+1 | conf |
| 2 | Temurin 17.0.21.1+2 | conf |
| 3 | OpenJDK 21.0.2+13 | conf |
| 4 | OpenJDK 25.0.2+10 | conf |

The inputs are `logging.properties`, `net.properties` and, starting with
Java 21 in these distributions, `jaxp.properties`. No local customizations
should be present in the JDKs used to regenerate them. Only use trusted
distribution images. The source files are normalized with each JDK's
`Properties.load` and `Properties.store`. The tool drops comments and
timestamps and sorts the escaped property lines. It measures
`java.security` separately and does not package it.

Run from the repository root with the paths to the five Java executables.
The generator also needs javac on PATH and the system liblz4.

```sh
tools/low-load python3 tools/runtime-properties.py --write "$JAVA8" "$JAVA11" "$JAVA17" "$JAVA21" "$JAVA25"
tools/low-load python3 tools/runtime-properties.py --check "$JAVA8" "$JAVA11" "$JAVA17" "$JAVA21" "$JAVA25"
```

Each file starts with a one-byte file presence mask followed by a little-endian
16-bit uncompressed size and one raw LZ4 HC level 9 block. Each record in the
block starts with a one-byte version mask followed by an escaped properties
line ending in LF. A present but empty file has no records for its bit.
The check compares decompressed contents so that encoder differences across
liblz4 versions are harmless.

The [algorithm restrictions](../../runtime_cli/archive/language/security/defaults.rs)
use shared fragments of `java.security` for the releases above. The named
curves list is shared with the [signed JAR metadata](../../java/jar_signing.rs).
The corresponding upstream configuration files include
[8u514](https://github.com/openjdk/jdk8u/blob/jdk8u514-ga/jdk/src/share/lib/security/java.security-linux),
[11.0.33](https://github.com/openjdk/jdk11u/blob/jdk-11.0.33%2B1/src/java.base/share/conf/security/java.security)
and [17.0.21](https://github.com/openjdk/jdk17u/blob/jdk-17.0.21%2B2/src/java.base/share/conf/security/java.security).
