// OpenJDK 25 compiler fixture: test/langtools/tools/javac/limits/ArrayDims4.java
class Compileee6f2c779c8cTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/limits");
        fixture("ArrayDims4.out",
                "ArrayDims4.java:11:23: compiler.err.limit.dimensions\n1 error\n");
        fixture("ArrayDims4.java",
                "\n\n\n\n\n\n\n\n\nclass ArrayDims4 {\n    static Object y = new Object\n        [1][][][][][][][][][]\n        [][][][][][][][][][]\n        [][][][][][][][][][]\n        [][][][][][][][][][]\n        [][][][][][][][][][]\n        [][][][][][][][][][]\n        [][][][][][][][][][]\n        [][][][][][][][][][]\n        [][][][][][][][][][]\n        [][][][][][][][][][]\n        [][][][][][][][][][]\n        [][][][][][][][][][]\n        [][][][][][][][][][]\n        [][][][][][][][][][]\n        [][][][][][][][][][]\n        [][][][][][][][][][]\n        [][][][][][][][][][]\n        [][][][][][][][][][]\n        [][][][][][][][][][]\n        [][][][][][][][][][]\n        [][][][][][][][][][]\n        [][][][][][][][][][]\n        [][][][][][][][][][]\n        [][][][][][][][][][]\n        [][][][][][][][][][]\n        [][][][][][]; // 256 = too many\n}\n");
        checkCompile(true, "ArrayDims4.out", "-XDrawDiagnostics", "ArrayDims4.java");
    }
}
