// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/6946618/T6946618c.java
class Compile55279f6a0660Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/6946618");
        fixture("T6946618c.out",
                "T6946618c.java:13:24: compiler.err.type.found.req: ? extends java.lang.String, (compiler.misc.type.req.exact)\nT6946618c.java:14:24: compiler.err.type.found.req: ? super java.lang.String, (compiler.misc.type.req.exact)\nT6946618c.java:15:24: compiler.err.type.found.req: ?, (compiler.misc.type.req.exact)\n3 errors\n");
        fixture("T6946618c.java",
                "\n\n\n\n\n\n\n\nclass T6946618c {\n    static class C<T> { }\n\n    void test() {\n        C<?> c1 = new C<? extends String>();\n        C<?> c2 = new C<? super String>();\n        C<?> c3 = new C<?>();\n    }\n}\n");
        checkCompile(true, "T6946618c.out", "-XDrawDiagnostics", "T6946618c.java");
    }
}
