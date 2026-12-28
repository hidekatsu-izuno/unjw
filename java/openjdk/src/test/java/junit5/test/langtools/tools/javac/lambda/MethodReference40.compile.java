// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/MethodReference40.java
class Compile3fdcead1addcTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("MethodReference40.out",
                "MethodReference40.java:21:23: compiler.err.prob.found.req: (compiler.misc.invalid.mref: kindname.constructor, (compiler.misc.cant.apply.symbol: kindname.constructor, Inner, java.lang.String, MethodReference40.Sub,java.lang.String, kindname.class, MethodReference40.Sup.Inner, (compiler.misc.arg.length.mismatch)))\n1 error\n");
        fixture("MethodReference40.java",
                "\n\n\n\n\n\n\nclass MethodReference40 {\n\n    static class Sup {\n        class Inner {\n            Inner(String val) { }\n        }\n    }\n\n    static class Sub extends Sup {\n\n        interface SAM { Sup.Inner m(Sub x, String str); }\n\n        void test() {\n            SAM var = Sub.Inner::new;\n        }\n    }\n}\n");
        checkCompile(true, "MethodReference40.out", "-XDrawDiagnostics", "MethodReference40.java");
    }
}
