// OpenJDK 25 compiler fixture: test/langtools/tools/javac/rawDiags/Warning.java
class Compiled0fa49e84728Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/rawDiags");
        fixture("Warning.out",
                "Warning.java:15:14: compiler.warn.unchecked.call.mbr.of.raw.type: add(E), java.util.Set\n1 warning\n");
        fixture("Warning.java",
                "\n\n\n\n\n\n\nimport java.util.HashSet;\nimport java.util.Set;\n\nclass Warning\n{\n    static void useUnchecked() {\n        Set s = new HashSet<String>();\n        s.add(\"abc\");\n    }\n}\n");
        checkCompile(false, "Warning.out", "-XDrawDiagnostics", "-Xlint:unchecked", "Warning.java");
    }
}
