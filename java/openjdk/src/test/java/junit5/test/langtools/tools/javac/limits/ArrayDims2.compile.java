// OpenJDK 25 compiler fixture: test/langtools/tools/javac/limits/ArrayDims2.java
class Compile369cef2e8277Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/limits");
        fixture("ArrayDims2.out",
                "ArrayDims2.java:37:22: compiler.err.limit.dimensions\n1 error\n");
        fixture("ArrayDims2.java",
                "\n\n\n\n\n\n\n\n\nclass ArrayDims2 {\n    static Object\n        [][][][][][][][][][]\n        [][][][][][][][][][]\n        [][][][][][][][][][]\n        [][][][][][][][][][]\n        [][][][][][][][][][]\n        [][][][][][][][][][]\n        [][][][][][][][][][]\n        [][][][][][][][][][]\n        [][][][][][][][][][]\n        [][][][][][][][][][]\n        [][][][][][][][][][]\n        [][][][][][][][][][]\n        [][][][][][][][][][]\n        [][][][][][][][][][]\n        [][][][][][][][][][]\n        [][][][][][][][][][]\n        [][][][][][][][][][]\n        [][][][][][][][][][]\n        [][][][][][][][][][]\n        [][][][][][][][][][]\n        [][][][][][][][][][]\n        [][][][][][][][][][]\n        [][][][][][][][][][]\n        [][][][][][][][][][]\n        [][][][][][][][][][]\n        [][][][][][] o; // 256 = too many\n}\n");
        checkCompile(true, "ArrayDims2.out", "-XDrawDiagnostics", "ArrayDims2.java");
    }
}
