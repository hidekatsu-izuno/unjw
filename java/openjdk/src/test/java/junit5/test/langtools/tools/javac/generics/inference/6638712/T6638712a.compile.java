// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/inference/6638712/T6638712a.java
class Compile5f78d5b3b82dTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/inference/6638712");
        fixture("T6638712a.out",
                "T6638712a.java:16:33: compiler.err.cant.apply.symbol: kindname.method, compound, java.lang.Iterable<? extends java.util.Comparator<? super T>>, java.util.List<java.util.Comparator<?>>, kindname.class, T6638712a, (compiler.misc.infer.no.conforming.assignment.exists: T, (compiler.misc.inconvertible.types: java.util.List<java.util.Comparator<?>>, java.lang.Iterable<? extends java.util.Comparator<? super T>>))\n1 error\n");
        fixture("T6638712a.java",
                "\n\n\n\n\n\n\n\nimport java.util.*;\n\nclass T6638712a {\n\n    <T> Comparator<T> compound(Iterable<? extends Comparator<? super T>> it) { return null; }\n\n    public void test(List<Comparator<?>> x) {\n        Comparator<String> c3 = compound(x);\n    }\n}\n");
        checkCompile(true, "T6638712a.out", "-XDrawDiagnostics", "T6638712a.java");
    }
}
