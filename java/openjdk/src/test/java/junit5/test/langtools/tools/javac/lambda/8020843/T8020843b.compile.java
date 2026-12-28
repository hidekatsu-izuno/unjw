// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/8020843/T8020843b.java
class Compile9c06b080d056Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda/8020843");
        fixture("T8020843b.out",
                "T8020843b.java:24:42: compiler.err.prob.found.req: (compiler.misc.invalid.mref: kindname.method, (compiler.misc.cant.apply.symbols: kindname.method, m, T8020843b,{(compiler.misc.inapplicable.method: kindname.method, T8020843b, m(int), (compiler.misc.no.conforming.assignment.exists: (compiler.misc.inconvertible.types: T8020843b, int))),(compiler.misc.inapplicable.method: kindname.method, T8020843b, m(java.lang.String), (compiler.misc.no.conforming.assignment.exists: (compiler.misc.inconvertible.types: T8020843b, java.lang.String)))}))\nT8020843b.java:25:52: compiler.err.prob.found.req: (compiler.misc.invalid.mref: kindname.method, (compiler.misc.cant.apply.symbols: kindname.method, m2, T8020843b,java.lang.String,{(compiler.misc.inapplicable.method: kindname.method, T8020843b, m2(int), (compiler.misc.no.conforming.assignment.exists: (compiler.misc.inconvertible.types: java.lang.String, int))),(compiler.misc.inapplicable.method: kindname.method, T8020843b, m2(long), (compiler.misc.no.conforming.assignment.exists: (compiler.misc.inconvertible.types: java.lang.String, long)))}))\n2 errors\n");
        fixture("T8020843b.java",
                "\n\n\n\n\n\n\nclass T8020843b {\n    interface Function<X, Y> {\n        Y m(X x);\n    }\n\n    interface BiFunction<X, Y, Z> {\n        Z m(X x, Y y);\n    }\n\n    Object m(int i) { return null; }\n    static Object m(String t) { return null; }\n\n    Object m2(int i) { return null; }\n    static Object m2(long t) { return null; }\n\n    static void test() {\n        Function<T8020843b, Object> f1 = T8020843b::m; //show bound case diag\n        BiFunction<T8020843b, String, Object> f2 = T8020843b::m2; //show unbound case diag\n    }\n}\n");
        checkCompile(true, "T8020843b.out", "-XDrawDiagnostics", "T8020843b.java");
    }
}
