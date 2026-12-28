// OpenJDK 25 compiler fixture: test/langtools/tools/javac/ExceptionalFinally2.java
class Compile18d6cb59f2d7Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("ExceptionalFinally2.out",
                "ExceptionalFinally2.java:22:11: compiler.err.except.never.thrown.in.try: ExceptionalFinally2.E\n1 error\n");
        fixture("ExceptionalFinally2.java",
                "\n\n\n\n\n\n\n\n\nclass ExceptionalFinally2 {\n    static class E extends Exception {}\n\n    public void t() throws E {}\n\n    void f() {\n        try {\n            try {\n                t();\n            } finally {\n                return;\n            }\n        } catch (E x) { // error: E can't be thrown in try block\n        }\n    }\n}\n");
        checkCompile(true, "ExceptionalFinally2.out", "-XDrawDiagnostics", "ExceptionalFinally2.java");
    }
}
