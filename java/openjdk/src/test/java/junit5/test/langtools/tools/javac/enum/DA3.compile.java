// OpenJDK 25 compiler fixture: test/langtools/tools/javac/enum/DA3.java
class Compiled6bdc50ca08dTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/enum");
        fixture("DA3.out",
                "DA3.java:13:17: compiler.err.illegal.enum.static.ref\n1 error\n");
        fixture("DA3.java",
                "\n\n\n\n\n\n\n\nenum T3 {\n    ;\n    static int N = 12;\n    T3() {\n        int M = N;\n    }\n}\n");
        checkCompile(true, "DA3.out", "-XDrawDiagnostics", "DA3.java");
    }
}
