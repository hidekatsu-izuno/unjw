// OpenJDK 25 compiler fixture: test/langtools/tools/javac/Diagnostics/6722234/T6722234b.java
class Compile908fb1d3d846Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/Diagnostics/6722234");
        fixture("T6722234b_1.out",
                "T6722234b.java:16:9: compiler.err.cant.apply.symbol: kindname.method, m, List<T>,List<T>, List<compiler.misc.type.captureof: 1, ? extends T6722234b>,List<compiler.misc.type.captureof: 2, ? extends T6722234b>, kindname.class, T6722234b, (compiler.misc.incompatible.eq.bounds: T, compiler.misc.type.captureof: 2, ? extends T6722234b,compiler.misc.type.captureof: 1, ? extends T6722234b)\n1 error\n");
        fixture("T6722234b.java",
                "\n\n\n\n\n\n\n\n\nimport java.util.*;\n\nclass T6722234b {\n    <T> void m(List<T> l1, List<T> l2) {}\n\n    void test(List<? extends T6722234b> list) {\n        m(list, list);\n    }\n}\n");
        fixture("T6722234b_2.out",
                "T6722234b.java:16:9: compiler.err.cant.apply.symbol: kindname.method, m, List<T>,List<T>, List<compiler.misc.captured.type: 1>,List<compiler.misc.captured.type: 2>, kindname.class, T6722234b, (compiler.misc.incompatible.eq.bounds: T, compiler.misc.captured.type: 2,compiler.misc.captured.type: 1)\n- compiler.misc.where.description.typevar: T,{(compiler.misc.where.typevar: T, Object, kindname.method, <T>m(List<T>,List<T>))}\n- compiler.misc.where.description.captured.1: compiler.misc.captured.type: 1,compiler.misc.captured.type: 2,{(compiler.misc.where.captured.1: compiler.misc.captured.type: 1, T6722234b, compiler.misc.type.null, ? extends T6722234b),(compiler.misc.where.captured.1: compiler.misc.captured.type: 2, T6722234b, compiler.misc.type.null, ? extends T6722234b)}\n1 error\n");
        checkCompile(true, "T6722234b_1.out", "-XDrawDiagnostics", "--diags=formatterOptions=simpleNames", "T6722234b.java");
        checkCompile(true, "T6722234b_2.out", "-XDrawDiagnostics", "--diags=formatterOptions=simpleNames,where", "T6722234b.java");
    }
}
