// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/7034511/T7034511a.java
class Compileef66923539a7Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/7034511");
        fixture("T7034511a.out",
                "T7034511a.java:18:14: compiler.err.cant.apply.symbol: kindname.method, foo, compiler.misc.type.captureof: 1, ?[], java.lang.String[], kindname.interface, T7034511a.A<T>, (compiler.misc.no.conforming.assignment.exists: (compiler.misc.inconvertible.types: java.lang.String[], compiler.misc.type.captureof: 1, ?[]))\n1 error\n");
        fixture("T7034511a.java",
                "\n\n\n\n\n\n\nclass T7034511a {\n\n    interface A<T> {\n        void foo(T x);\n    }\n\n    interface B<T> extends A<T[]> { }\n\n    static abstract class C implements B<Integer> {\n        <T extends B<?>> void test(T x, String[] ss) {\n            x.foo(ss);\n        }\n    }\n}\n");
        checkCompile(true, "T7034511a.out", "-XDrawDiagnostics", "T7034511a.java");
    }
}
