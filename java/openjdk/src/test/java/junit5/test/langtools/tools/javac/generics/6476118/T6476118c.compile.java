// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/6476118/T6476118c.java
class Compile007531606f91Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/6476118");
        fixture("T6476118c.out",
                "T6476118c.java:18:21: compiler.err.name.clash.same.erasure.no.override: foo, java.lang.Object, T6476118c.C, foo, java.lang.Integer, T6476118c.A\nT6476118c.java:19:21: compiler.err.name.clash.same.erasure.no.override: foo, java.lang.Number, T6476118c.C, foo, java.lang.Integer, T6476118c.B\n2 errors\n");
        fixture("T6476118c.java",
                "\n\n\n\n\n\n\nclass T6476118c {\n    static class A<T> {\n        public void foo(T t) { }\n    }\n\n    static class B<T extends Number> extends A<T> {\n        public void foo(T t) { }\n    }\n\n    static class C extends B<Integer> {\n        public void foo(Object o) { }\n        public void foo(Number o) { }\n    }\n\n    static class D extends C {} //check that no spurious diags generated here!\n}\n");
        checkCompile(true, "T6476118c.out", "-XDrawDiagnostics", "T6476118c.java");
    }
}
