// OpenJDK 25 compiler fixture: test/langtools/tools/javac/enum/NoFinal4.java
class Compile26cbb77e98f0Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/enum");
        fixture("NoFinal4.out",
                "NoFinal4.java:11:18: compiler.err.enum.no.finalize\n1 error\n");
        fixture("NoFinal4.java",
                "\n\n\n\n\n\n\n\nenum NoFinal4 {\n    A, B, C;\n    private void finalize() {\n        System.err.println(\"FISK\");\n    }\n}\n");
        checkCompile(true, "NoFinal4.out", "-XDrawDiagnostics", "NoFinal4.java");
    }
}
