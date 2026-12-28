// OpenJDK 25 compiler fixture: test/langtools/tools/javac/LocalInterface.java
class Compiled63bb24080cdTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("LocalInterface.out",
                "LocalInterface.java:10:9: compiler.err.intf.not.allowed.here\n1 error\n");
        fixture("LocalInterface.java",
                "\n\n\n\n\n\n\nclass LocalInterface {\n    void m() {\n        interface I {}\n    }\n}\n\n");
        checkCompile(true, "LocalInterface.out", "-XDrawDiagnostics", "--release", "15", "LocalInterface.java");
        checkCompile(false, null, "LocalInterface.java");
    }
}
