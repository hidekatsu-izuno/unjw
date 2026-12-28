// OpenJDK 25 compiler fixture: test/langtools/tools/javac/parser/T4881269.java
class Compile3f8adb886f1eTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/parser");
        fixture("T4881269.out",
                "T4881269.java:9:13: compiler.err.illegal.dot\nT4881269.java:10:27: compiler.err.illegal.dot\nT4881269.java:10:22: compiler.err.not.stmt\nT4881269.java:11:19: compiler.err.illegal.dot\n4 errors\n");
        fixture("T4881269.java",
                "\n\n\n\n\n\n\npublic class T4881269 {\n    java.io..PrintStream s;\n    void m() { System.err..println(); }\n    void m(Object.. o) { }\n}\n");
        checkCompile(true, "T4881269.out", "-XDrawDiagnostics", "T4881269.java");
    }
}
