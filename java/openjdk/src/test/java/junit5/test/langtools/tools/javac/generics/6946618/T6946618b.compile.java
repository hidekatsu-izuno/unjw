// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/6946618/T6946618b.java
class Compile3b94f8205d2bTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/6946618");
        fixture("T6946618b.out",
                "T6946618b.java:12:20: compiler.err.type.found.req: (compiler.misc.type.parameter: T), (compiler.misc.type.req.class)\n1 error\n");
        fixture("T6946618b.java",
                "\n\n\n\n\n\n\n\nclass T6946618b {\n    static class C<T> {\n      T makeT() {\n        return new T<>(); //error\n      }\n    }\n\n    static class D<S> {\n      C<S> makeC() {\n        return new C<>(); //ok\n      }\n    }\n}\n");
        checkCompile(true, "T6946618b.out", "-XDrawDiagnostics", "T6946618b.java");
    }
}
