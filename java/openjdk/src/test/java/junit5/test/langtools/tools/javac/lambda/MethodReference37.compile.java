// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/MethodReference37.java
class Compile87136eb74438Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("MethodReference37.out",
                "MethodReference37.java:24:38: compiler.err.prob.found.req: (compiler.misc.invalid.mref: kindname.constructor, (compiler.misc.cant.apply.symbol: kindname.constructor, Inner, compiler.misc.no.args, MethodReference37.Outer, kindname.class, MethodReference37.Outer.Inner, (compiler.misc.arg.length.mismatch)))\nMethodReference37.java:29:39: compiler.err.prob.found.req: (compiler.misc.invalid.mref: kindname.constructor, (compiler.misc.cant.apply.symbol: kindname.constructor, Inner, compiler.misc.no.args, MethodReference37.Outer, kindname.class, MethodReference37.Outer.Inner, (compiler.misc.arg.length.mismatch)))\nMethodReference37.java:34:40: compiler.err.prob.found.req: (compiler.misc.invalid.mref: kindname.constructor, (compiler.misc.cant.apply.symbol: kindname.constructor, Inner, compiler.misc.no.args, MethodReference37.Outer, kindname.class, MethodReference37.Outer.Inner, (compiler.misc.arg.length.mismatch)))\nMethodReference37.java:38:41: compiler.err.prob.found.req: (compiler.misc.invalid.mref: kindname.constructor, (compiler.misc.cant.apply.symbol: kindname.constructor, Inner, compiler.misc.no.args, MethodReference37.Outer, kindname.class, MethodReference37.Outer.Inner, (compiler.misc.arg.length.mismatch)))\n4 errors\n");
        fixture("MethodReference37.java",
                "\n\n\n\n\n\n\n\n\nclass MethodReference37 {\n\n    interface SAM1<R> {\n        R invoke();\n    }\n\n    interface SAM2<R, A> {\n        R invoke(A a);\n    }\n\n    static class Outer {\n        class Inner { }\n\n        void test1() {\n            SAM2<Inner, Outer> sam = Inner::new;\n        }\n\n        void test2() {\n            SAM1<Inner> sam0 = Inner::new;\n            SAM2<Inner, Outer> sam1 = Inner::new;\n        }\n    }\n\n    static void test1() {\n        SAM2<Outer.Inner, Outer> sam = Outer.Inner::new;\n    }\n\n    void test2() {\n        SAM2<Outer.Inner, Outer> sam1 = Outer.Inner::new;\n    }\n}\n");
        checkCompile(true, "MethodReference37.out", "-XDrawDiagnostics", "MethodReference37.java");
    }
}
