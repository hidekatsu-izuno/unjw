// OpenJDK 25 compiler fixture: test/langtools/tools/javac/enum/DA1.java
class Compileb0df1ad7c326Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/enum");
        fixture("DA1.out",
                "DA1.java:12:13: compiler.err.illegal.enum.static.ref\n1 error\n");
        fixture("DA1.java",
                "\n\n\n\n\n\n\n\nenum T1 {\n    ;\n    static int N = 12;\n    int M = N;\n}\n");
        checkCompile(true, "DA1.out", "-XDrawDiagnostics", "DA1.java");
    }
}
