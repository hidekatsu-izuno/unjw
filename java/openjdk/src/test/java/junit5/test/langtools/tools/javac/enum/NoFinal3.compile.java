// OpenJDK 25 compiler fixture: test/langtools/tools/javac/enum/NoFinal3.java
class Compile484e444efb85Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/enum");
        fixture("NoFinal3.out",
                "NoFinal3.java:11:17: compiler.err.enum.no.finalize\n1 error\n");
        fixture("NoFinal3.java",
                "\n\n\n\n\n\n\n\nenum NoFinal3 {\n    A, B, C;\n    public void finalize() {\n        System.err.println(\"FISK\");\n    }\n}\n");
        checkCompile(true, "NoFinal3.out", "-XDrawDiagnostics", "NoFinal3.java");
    }
}
