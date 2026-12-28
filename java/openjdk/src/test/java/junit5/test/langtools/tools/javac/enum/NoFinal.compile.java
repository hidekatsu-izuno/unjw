// OpenJDK 25 compiler fixture: test/langtools/tools/javac/enum/NoFinal.java
class Compile78b2104c61b0Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/enum");
        fixture("NoFinal.out",
                "NoFinal.java:11:24: compiler.err.enum.no.finalize\n1 error\n");
        fixture("NoFinal.java",
                "\n\n\n\n\n\n\n\nenum NoFinal {\n    A {\n        protected void finalize() {\n            System.err.println(\"FISK\");\n        }\n    };\n}\n");
        checkCompile(true, "NoFinal.out", "-XDrawDiagnostics", "NoFinal.java");
    }
}
