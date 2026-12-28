// OpenJDK 25 compiler fixture: test/langtools/tools/javac/defaultMethods/Neg06.java
class Compiled95a51897f86Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/defaultMethods");
        fixture("Neg06.out",
                "Neg06.java:10:37: compiler.err.missing.ret.stmt\n1 error\n");
        fixture("Neg06.java",
                "\n\n\n\n\n\nclass Neg06 {\n\n    interface A {\n        default String m() { C.m(); }\n    }\n\n    static class C {\n        static String m() { return \"\"; }\n    }\n}\n");
        checkCompile(true, "Neg06.out", "-XDrawDiagnostics", "Neg06.java");
    }
}
