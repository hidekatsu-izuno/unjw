// OpenJDK 25 compiler fixture: test/langtools/tools/javac/warnings/MaxWarnsRecompile.java
class Compilefb3a1dc61bbaTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/warnings");
        fixture("MaxWarnsRecompile.max1.out",
                "MaxWarnsRecompile.java:11:3: compiler.warn.raw.class.use: java.util.List, java.util.List<E>\n1 warning\nonly showing the first 1 warnings, of 4 total; use -Xmaxwarns if you would like to see more\n");
        fixture("MaxWarnsRecompile.java",
                "import java.util.List;\n\n\n\n\n\n\n\npublic class MaxWarnsRecompile {\n\n  List x1;\n  List x2;\n  List x3;\n  List x4;\n}\n");
        fixture("MaxWarnsRecompile.all.out",
                "MaxWarnsRecompile.java:11:3: compiler.warn.raw.class.use: java.util.List, java.util.List<E>\nMaxWarnsRecompile.java:12:3: compiler.warn.raw.class.use: java.util.List, java.util.List<E>\nMaxWarnsRecompile.java:13:3: compiler.warn.raw.class.use: java.util.List, java.util.List<E>\nMaxWarnsRecompile.java:14:3: compiler.warn.raw.class.use: java.util.List, java.util.List<E>\n4 warnings");
        fixture("suppress/pack/package-info.java", "/* /nodynamiccopyright/ */\n@DeprecatedClass\npackage pack;\n\nimport pack.DeprecatedClass;\n");
        checkCompile(false, "MaxWarnsRecompile.max1.out", "-XDrawDiagnostics", "-Xlint:all", "-Xmaxwarns", "1", "MaxWarnsRecompile.java");
        checkCompile(false, "MaxWarnsRecompile.all.out", "-XDrawDiagnostics", "-Xlint:all", "-Xmaxwarns", "4", "MaxWarnsRecompile.java");
    }
}
