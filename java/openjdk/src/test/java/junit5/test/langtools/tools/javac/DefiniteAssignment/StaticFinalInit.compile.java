// OpenJDK 25 compiler fixture: test/langtools/tools/javac/DefiniteAssignment/StaticFinalInit.java
class Compilea825d6f88508Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/DefiniteAssignment");
        fixture("StaticFinalInit.out",
                "StaticFinalInit.java:8:22: compiler.err.var.might.not.have.been.initialized: i\n1 error\n");
        fixture("StaticFinalInit.java",
                "\n\n\n\n\n\nclass StaticFinalInit {\n    static final int i;\n}\n");
        checkCompile(true, "StaticFinalInit.out", "-XDrawDiagnostics", "StaticFinalInit.java");
    }
}
