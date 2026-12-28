// OpenJDK 25 compiler fixture: test/langtools/tools/javac/enum/NoFinal5.java
class Compileb1679aa45a9dTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/enum");
        fixture("NoFinal5.out",
                "NoFinal5.java:11:10: compiler.err.enum.no.finalize\n1 error\n");
        fixture("NoFinal5.java",
                "\n\n\n\n\n\n\n\nenum NoFinal5 {\n    A, B, C;\n    void finalize() {\n        System.err.println(\"FISK\");\n    }\n}\n");
        checkCompile(true, "NoFinal5.out", "-XDrawDiagnostics", "NoFinal5.java");
    }
}
