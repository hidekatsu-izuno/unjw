// OpenJDK 25 compiler fixture: test/langtools/tools/javac/Diagnostics/6864382/T6864382.java
class Compileeaacc8b23146Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/Diagnostics/6864382");
        fixture("T6864382.out",
                "T6864382.java:9:27: compiler.err.type.found.req: (compiler.misc.type.parameter: T), (compiler.misc.type.req.class)\n1 error\n");
        fixture("T6864382.java",
                "\n\n\n\n\n\n\n\nclass T6864382<T> extends T {}\n");
        checkCompile(true, "T6864382.out", "-XDrawDiagnostics", "T6864382.java");
    }
}
