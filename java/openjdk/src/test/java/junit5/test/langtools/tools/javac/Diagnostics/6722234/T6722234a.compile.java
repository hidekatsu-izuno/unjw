// OpenJDK 25 compiler fixture: test/langtools/tools/javac/Diagnostics/6722234/T6722234a.java
class Compile946610c5ee68Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/Diagnostics/6722234");
        fixture("T6722234a_1.out",
                "T6722234a.java:12:9: compiler.err.cant.apply.symbol: kindname.method, m, compiler.misc.type.var: T, 1, compiler.misc.type.var: T, 2, kindname.class, T6722234a<compiler.misc.type.var: T, 1>, (compiler.misc.no.conforming.assignment.exists: (compiler.misc.inconvertible.types: compiler.misc.type.var: T, 2, compiler.misc.type.var: T, 1))\n1 error\n");
        fixture("T6722234a.java",
                "\n\n\n\n\n\n\n\n\nclass T6722234a<T extends String> {\n    <T extends Integer> void test(T t) {\n        m(t);\n    }\n    void m(T t) {}\n}\n");
        fixture("T6722234a_2.out",
                "T6722234a.java:12:9: compiler.err.cant.apply.symbol: kindname.method, m, compiler.misc.type.var: T, 1, compiler.misc.type.var: T, 2, kindname.class, T6722234a<compiler.misc.type.var: T, 1>, (compiler.misc.no.conforming.assignment.exists: (compiler.misc.inconvertible.types: compiler.misc.type.var: T, 2, compiler.misc.type.var: T, 1))\n- compiler.misc.where.description.typevar.1: compiler.misc.type.var: T, 1,compiler.misc.type.var: T, 2,{(compiler.misc.where.typevar: compiler.misc.type.var: T, 1, java.lang.String, kindname.class, T6722234a),(compiler.misc.where.typevar: compiler.misc.type.var: T, 2, java.lang.Integer, kindname.method, <compiler.misc.type.var: T, 2>test(compiler.misc.type.var: T, 2))}\n1 error\n");
        checkCompile(true, "T6722234a_1.out", "-XDrawDiagnostics", "--diags=formatterOptions=disambiguateTvars", "T6722234a.java");
        checkCompile(true, "T6722234a_2.out", "-XDrawDiagnostics", "--diags=formatterOptions=disambiguateTvars,where", "T6722234a.java");
    }
}
