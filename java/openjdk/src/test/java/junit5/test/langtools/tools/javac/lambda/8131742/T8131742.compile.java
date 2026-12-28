// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/8131742/T8131742.java
class Compilecc03d02ce5ffTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda/8131742");
        fixture("T8131742.out",
                "T8131742.java:8:39: compiler.err.this.as.identifier\nT8131742.java:16:12: compiler.err.expected: token.identifier\n2 errors\n");
        fixture("T8131742.java",
                "\n\n\n\n\n\nclass T8131742 {\n    static Runnable r = (__GAR BAGE__.this) -> { };\n\n    interface F {\n        void apply(E e);\n    }\n    enum E {\n        ONE\n    }\n    F f = (E.ONE) -> {};\n}\n");
        checkCompile(true, "T8131742.out", "-XDrawDiagnostics", "T8131742.java");
    }
}
