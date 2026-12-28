// OpenJDK 25 compiler fixture: test/langtools/tools/javac/cycle/T8193561.java
class Compile251cbdc81fbcTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/cycle");
        fixture("T8193561.out",
                "T8193561.java:9:1: compiler.err.cyclic.inheritance: p.T8193561\n1 error\n");
        fixture("T8193561.java",
                "\n\n\n\n\n\npackage p;\n\ninterface T8193561 extends p.T8193561.I {\n\n    interface I  extends T8193561 {\n        default boolean m() {\n            return false;\n        }\n    }\n\n    default boolean m() {\n        return false;\n    }\n\n}\n");
        checkCompile(true, "T8193561.out", "-XDrawDiagnostics", "T8193561.java");
    }
}
