// OpenJDK 25 compiler fixture: test/langtools/tools/javac/enum/NoFinal2.java
class Compile39222656cb91Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/enum");
        fixture("NoFinal2.out",
                "NoFinal2.java:11:20: compiler.err.enum.no.finalize\n1 error\n");
        fixture("NoFinal2.java",
                "\n\n\n\n\n\n\n\nenum NoFinal2 {\n    A, B, C;\n    protected void finalize() {\n        System.err.println(\"FISK\");\n    }\n}\n");
        checkCompile(true, "NoFinal2.out", "-XDrawDiagnostics", "NoFinal2.java");
    }
}
