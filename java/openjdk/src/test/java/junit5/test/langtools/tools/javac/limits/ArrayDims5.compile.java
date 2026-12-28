// OpenJDK 25 compiler fixture: test/langtools/tools/javac/limits/ArrayDims5.java
class Compilef806636eaebfTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/limits");
        fixture("ArrayDims5.out",
                "ArrayDims5.java:20:9: compiler.err.limit.dimensions\n1 error\n");
        fixture("ArrayDims5.java",
                "\n\n\n\n\n\n\n\n\npublic abstract class ArrayDims5 {\n    abstract int\n        [][][][][][][][][][][][][][][][]\n        [][][][][][][][][][][][][][][][]\n        [][][][][][][][][][][][][][][][]\n        [][][][][][][][][][][][][][][][]\n        [][][][][][][][][][][][][][][][]\n        [][][][][][][][][][][][][][][][]\n        [][][][][][][][][][][][][][][][]\n        [][][][][][][][][][][][][][][][]\n        f()\n        [][][][][][][][][][][][][][][][]\n        [][][][][][][][][][][][][][][][]\n        [][][][][][][][][][][][][][][][]\n        [][][][][][][][][][][][][][][][]\n        [][][][][][][][][][][][][][][][]\n        [][][][][][][][][][][][][][][][]\n        [][][][][][][][][][][][][][][][]\n        [][][][][][][][][][][][][][][][];\n}\n");
        checkCompile(true, "ArrayDims5.out", "-XDrawDiagnostics", "ArrayDims5.java");
    }
}
