// OpenJDK 25 compiler fixture: test/langtools/tools/javac/Diagnostics/6862608/T6862608a.java
class Compilea1ec922ec26cTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/Diagnostics/6862608");
        fixture("T6862608a.out",
                "T6862608a.java:19:33: compiler.err.cant.apply.symbol: kindname.method, compound, java.lang.Iterable<? extends java.util.Comparator<? super T>>, java.util.List<java.util.Comparator<?>>, kindname.class, T6862608a, (compiler.misc.infer.no.conforming.assignment.exists: T, (compiler.misc.inconvertible.types: java.util.List<java.util.Comparator<?>>, java.lang.Iterable<? extends java.util.Comparator<? super T>>))\n- compiler.misc.where.description.typevar: T,{(compiler.misc.where.typevar: T, java.lang.Object, kindname.method, <T>compound(java.lang.Iterable<? extends java.util.Comparator<? super T>>))}\n1 error\n");
        fixture("T6862608a.java",
                "\n\n\n\n\n\n\n\n\nimport java.util.*;\n\nclass T6862608a {\n\n    <T> Comparator<T> compound(Iterable<? extends Comparator<? super T>> it) {\n        return null;\n    }\n\n    public void test(List<Comparator<?>> x) {\n        Comparator<String> c3 = compound(x);\n    }\n}\n");
        checkCompile(true, "T6862608a.out", "-XDrawDiagnostics", "--diags=formatterOptions=disambiguateTvars,where", "T6862608a.java");
    }
}
