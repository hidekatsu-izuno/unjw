// OpenJDK 25 compiler fixture: test/langtools/tools/javac/enum/DA2.java
class Compile8c6e90bee047Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/enum");
        fixture("DA2.out",
                "DA2.java:13:17: compiler.err.illegal.enum.static.ref\n1 error\n");
        fixture("DA2.java",
                "\n\n\n\n\n\n\n\nenum T2 {\n    ;\n    static int N = 12;\n    {\n        int M = N;\n    }\n}\n");
        checkCompile(true, "DA2.out", "-XDrawDiagnostics", "DA2.java");
    }
}
