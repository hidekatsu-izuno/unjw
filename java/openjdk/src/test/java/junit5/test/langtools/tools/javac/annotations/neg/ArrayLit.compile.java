// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/neg/ArrayLit.java
class Compile57ddd1b64d3bTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/neg");
        fixture("ArrayLit.out",
                "ArrayLit.java:10:15: compiler.err.new.not.allowed.in.annotation\n1 error\n");
        fixture("ArrayLit.java",
                "\n\n\n\n\n\n\n\n\n@ArrayLit(new int[] {1, 2, 3})\n@interface ArrayLit {\n    int[] value();\n}\n");
        checkCompile(true, "ArrayLit.out", "-XDrawDiagnostics", "ArrayLit.java");
    }
}
