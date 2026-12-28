// OpenJDK 25 compiler fixture: test/langtools/tools/javac/staticImport/6537020/T6537020.java
class Compile22546b742defTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/staticImport/6537020");
        fixture("T6537020.out",
                "T6537020.java:25:16: compiler.err.ref.ambiguous: s, kindname.variable, s, p.T6537020.A, kindname.variable, s, p.T6537020.B\n1 error\n");
        fixture("T6537020.java",
                "\n\n\n\n\n\n\n\npackage p;\n\nimport static p.T6537020.C.s;\n\nclass T6537020 {\n\n    static class A {\n       static String s;\n    }\n\n    interface B {\n       String s = \"\";\n    }\n\n    static class C extends A implements B { }\n\n    Object o = s;\n}\n");
        checkCompile(true, "T6537020.out", "-XDrawDiagnostics", "T6537020.java");
    }
}
