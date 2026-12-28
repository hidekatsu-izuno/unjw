// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/7034019/T7034019c.java
class Compilee93487e25b6cTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/7034019");
        fixture("T7034019c.out",
                "T7034019c.java:18:20: compiler.err.name.clash.same.erasure.no.override: foo, , T7034019c.B, foo, , T7034019c.A\nT7034019c.java:20:14: compiler.err.ref.ambiguous: foo, kindname.method, <T>foo(), T7034019c.B, kindname.method, <T>foo(), T7034019c.A\n2 errors\n");
        fixture("T7034019c.java",
                "\n\n\n\n\n\n\n\nclass T7034019c {\n    interface A {\n        abstract <T extends Number> T foo();\n    }\n\n    interface B {\n        abstract <T> T foo();\n    }\n\n    static class C<T extends A & B> {\n        void test(T x) {\n            x.foo();\n        }\n    }\n}\n");
        checkCompile(true, "T7034019c.out", "-XDrawDiagnostics", "T7034019c.java");
    }
}
