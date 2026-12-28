// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/7007615/T7007615.java
class Compilec470cfc9c2e4Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/7007615");
        fixture("T7007615.out",
                "T7007615.java:21:14: compiler.err.name.clash.same.erasure.no.override: foo, java.lang.Number, T6985719a.DX, foo, java.lang.Integer, T6985719a.AX\nT7007615.java:22:14: compiler.err.name.clash.same.erasure.no.override: bar, T6985719a.BX<?>, T6985719a.DX, bar, T6985719a.BX, T6985719a.BX\n2 errors\n");
        fixture("T7007615.java",
                "\n\n\n\n\n\n\n\nclass T6985719a {\n    class AX<T extends Number> {\n        void foo(T t) { }\n    }\n\n    class BX<S extends Integer> extends AX<S> {\n        @Override\n        void foo(S t) { }\n        void bar(BX bx){}\n    }\n\n    class DX extends BX<Integer> {\n        void foo(Number t) { }\n        void bar(BX<?> bx) { }\n\n        @Override\n        void foo(Integer t) { }\n    }\n}\n");
        checkCompile(true, "T7007615.out", "-XDrawDiagnostics", "T7007615.java");
    }
}
