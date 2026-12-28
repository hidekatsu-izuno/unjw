// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/methodReference/MethodRefIntColonColonNewTest.java
class Compileb06622088ea5Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda/methodReference");
        fixture("MethodRefIntColonColonNewTest.out",
                "MethodRefIntColonColonNewTest.java:17:35: compiler.err.type.found.req: int, (compiler.misc.type.req.class.array)\nMethodRefIntColonColonNewTest.java:18:10: compiler.err.cant.apply.symbol: kindname.method, m, java.lang.Object, compiler.misc.no.args, kindname.interface, MethodRefIntColonColonNewTest.SAM<T>, (compiler.misc.arg.length.mismatch)\n2 errors\n");
        fixture("MethodRefIntColonColonNewTest.java",
                "\n\n\n\n\n\n\npublic class MethodRefIntColonColonNewTest {\n\n    interface SAM<T> {\n        T m(T s);\n    }\n\n    static <T> SAM<T> infmethod(SAM<T> t) { return t; }\n\n    public static void meth() {\n        SAM<Object> s = infmethod(int::new);\n        s.m();\n    }\n}\n");
        checkCompile(true, "MethodRefIntColonColonNewTest.out", "-XDrawDiagnostics", "MethodRefIntColonColonNewTest.java");
    }
}
