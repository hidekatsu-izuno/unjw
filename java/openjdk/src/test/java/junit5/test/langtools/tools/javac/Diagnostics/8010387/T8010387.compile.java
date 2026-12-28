// OpenJDK 25 compiler fixture: test/langtools/tools/javac/Diagnostics/8010387/T8010387.java
class Compilec51fba518a60Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/Diagnostics/8010387");
        fixture("T8010387.out",
                "T8010387.java:12:9: compiler.err.cant.apply.symbol: kindname.method, m, T8010387.F<? extends X>, compiler.misc.anonymous.class: T8010387.F<P>, kindname.class, T8010387<X>, (compiler.misc.infer.no.conforming.assignment.exists: T, (compiler.misc.inconvertible.types: compiler.misc.anonymous.class: T8010387.F<P>, T8010387.F<? extends X>))\n- compiler.misc.where.description.typevar.1: X,P,T,{(compiler.misc.where.typevar: X, java.lang.Object, kindname.class, T8010387),(compiler.misc.where.typevar: P, java.lang.Object, kindname.method, <P>test()),(compiler.misc.where.typevar: T, java.lang.Object, kindname.method, <T>m(T8010387.F<? extends X>))}\n1 error\n");
        fixture("T8010387.java",
                "\n\n\n\n\n\nabstract class T8010387<X> {\n\n    interface F<X> { }\n\n    <P> void test() {\n        m(new F<P>() { });\n    }\n\n\n    abstract <T> T8010387<?> m(F<? extends X> fx);\n}\n");
        checkCompile(true, "T8010387.out", "-XDrawDiagnostics", "--diags=formatterOptions=disambiguateTvars,where", "T8010387.java");
    }
}
