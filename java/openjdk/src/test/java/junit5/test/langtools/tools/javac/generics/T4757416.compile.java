// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/T4757416.java
class Compile52e9825164c0Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics");
        fixture("T4757416.out",
                "T4757416.java:14:23: compiler.err.name.clash.same.erasure.no.override.1: class, D, id, java.lang.String, T4756416.C, id, java.lang.Integer, T4756416.I\nT4757416.java:15:24: compiler.err.name.clash.same.erasure.no.override.1: class, D, id, java.lang.Integer, T4756416.I, id, java.lang.String, T4756416.C\n2 errors\n");
        fixture("T4757416.java",
                "\n\n\n\n\n\n\n\n\nclass T4756416 {\n    static class C<A> { A id ( A x) { return x; } }\n    interface I<A> { A id(A x); }\n    static class D extends C<String> implements I<Integer> {\n        public String id(String x) { return x; }\n        public Integer id(Integer x) { return x; }\n    }\n}\n");
        checkCompile(true, "T4757416.out", "-XDrawDiagnostics", "T4757416.java");
    }
}
