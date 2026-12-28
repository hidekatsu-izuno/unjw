// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/6946618/T6946618a.java
class Compile20cd36bf4f22Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/6946618");
        fixture("T6946618a.out",
                "T6946618a.java:12:20: compiler.err.type.found.req: (compiler.misc.type.parameter: T), (compiler.misc.type.req.class)\n1 error\n");
        fixture("T6946618a.java",
                "\n\n\n\n\n\n\n\nclass T6946618a {\n    static class C<T> {\n      T makeT() {\n        return new T(); //error\n      }\n    }\n\n    static class D<S> {\n      C<S> makeC() {\n        return new C<S>(); //ok\n      }\n    }\n}\n");
        checkCompile(true, "T6946618a.out", "-XDrawDiagnostics", "T6946618a.java");
    }
}
