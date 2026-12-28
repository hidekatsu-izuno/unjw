// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/inference/6638712/T6638712c.java
class Compile4bb5ffd486f7Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/inference/6638712");
        fixture("T6638712c.out",
                "T6638712c.java:16:9: compiler.err.cant.apply.symbol: kindname.method, sort, T[],java.util.Comparator<? super T>, java.lang.Enum[],java.util.Comparator<java.lang.Enum<?>>, kindname.class, T6638712c, (compiler.misc.infer.no.conforming.assignment.exists: T, (compiler.misc.inconvertible.types: java.util.Comparator<java.lang.Enum<?>>, java.util.Comparator<? super java.lang.Enum>))\n1 error\n");
        fixture("T6638712c.java",
                "\n\n\n\n\n\n\n\nimport java.util.*;\n\nclass T6638712c {\n\n    <T> T sort(T[] a, Comparator<? super T> c) { return null; }\n\n    void test(Enum[] e, Comparator<Enum<?>> comp) {\n        sort(e, comp);\n    }\n}\n");
        checkCompile(true, "T6638712c.out", "-XDrawDiagnostics", "T6638712c.java");
    }
}
