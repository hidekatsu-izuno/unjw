// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/MethodReference20.java
class Compile6fc3b6a39915Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("MethodReference20.out",
                "MethodReference20.java:21:26: compiler.err.prob.found.req: (compiler.misc.invalid.mref: kindname.constructor, (compiler.misc.cant.apply.symbol: kindname.constructor, MethodReference20, java.lang.String, java.lang.Integer, kindname.class, MethodReference20<X>, (compiler.misc.no.conforming.assignment.exists: (compiler.misc.inconvertible.types: java.lang.Integer, java.lang.String))))\nMethodReference20.java:22:9: compiler.err.cant.apply.symbol: kindname.method, test, MethodReference20.SAM<java.lang.Integer>, @14, kindname.class, MethodReference20<X>, (compiler.misc.no.conforming.assignment.exists: (compiler.misc.invalid.mref: kindname.constructor, (compiler.misc.cant.apply.symbol: kindname.constructor, MethodReference20, java.lang.String, java.lang.Integer, kindname.class, MethodReference20<X>, (compiler.misc.no.conforming.assignment.exists: (compiler.misc.inconvertible.types: java.lang.Integer, java.lang.String)))))\n2 errors\n");
        fixture("MethodReference20.java",
                "\n\n\n\n\n\n\n\n\nclass MethodReference20<X> {\n\n    MethodReference20(X x) { }\n\n    interface SAM<Z> {\n        MethodReference20<Z> m(Z z);\n    }\n\n    static void test(SAM<Integer> s) {   }\n\n    public static void meth() {\n        SAM<Integer> s = MethodReference20<String>::new;\n        test(MethodReference20<String>::new);\n    }\n}\n");
        checkCompile(true, "MethodReference20.out", "-XDrawDiagnostics", "MethodReference20.java");
    }
}
