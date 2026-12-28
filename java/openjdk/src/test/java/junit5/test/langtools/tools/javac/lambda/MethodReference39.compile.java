// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/MethodReference39.java
class Compile9ea793681480Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("MethodReference39.out",
                "MethodReference39.java:22:23: compiler.err.prob.found.req: (compiler.misc.invalid.mref: kindname.constructor, (compiler.misc.cant.apply.symbol: kindname.constructor, Inner, java.lang.String, MethodReference39.Sup,java.lang.String, kindname.class, MethodReference39.Sub.Inner, (compiler.misc.arg.length.mismatch)))\n1 error\n");
        fixture("MethodReference39.java",
                "\n\n\n\n\n\n\nclass MethodReference39 {\n\n    static class Sup {}\n\n\n    static class Sub extends Sup {\n\n        interface SAM { Sup m(Sup x, String str); }\n\n        class Inner extends Sup {\n            Inner(String val) { }\n        }\n\n        void test() {\n            SAM var = Sub.Inner::new;;\n        }\n    }\n}\n");
        checkCompile(true, "MethodReference39.out", "-XDrawDiagnostics", "MethodReference39.java");
    }
}
