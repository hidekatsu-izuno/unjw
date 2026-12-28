// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T6567414.java
class Compile2378c623c25cTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("T6567414.out",
                "T6567414.java:8:3: compiler.err.unreported.exception.need.to.catch.or.throw: java.lang.Exception\n1 error\n");
        fixture("T6567414.java",
                "\n\n\n\n\n\nenum Test {\n  FOO;\n  Test() throws Exception {}\n}\n\n");
        checkCompile(true, "T6567414.out", "-XDrawDiagnostics", "T6567414.java");
    }
}
