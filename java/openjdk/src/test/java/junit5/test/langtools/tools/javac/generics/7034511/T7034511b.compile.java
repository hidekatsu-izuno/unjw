// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/7034511/T7034511b.java
class Compile54f894a5ed58Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/7034511");
        fixture("T7034511b.out",
                "T7034511b.java:14:11: compiler.err.cant.apply.symbol: kindname.method, toArray, compiler.misc.type.captureof: 1, ?[], java.lang.Object[], kindname.class, T7034511b.MyList<E>, (compiler.misc.no.conforming.assignment.exists: (compiler.misc.inconvertible.types: java.lang.Object[], compiler.misc.type.captureof: 1, ?[]))\n1 error\n");
        fixture("T7034511b.java",
                "\n\n\n\n\n\n\nclass T7034511b {\n    static class MyList<E> {\n        E toArray(E[] e) { return null; }\n    }\n\n    void test(MyList<?> ml, Object o[]) {\n        ml.toArray(o);\n    }\n}\n");
        checkCompile(true, "T7034511b.out", "-XDrawDiagnostics", "T7034511b.java");
    }
}
