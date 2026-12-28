// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/MethodReference09.java
class Compile03f698e19282Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("MethodReference09.out",
                "MethodReference09.java:21:23: compiler.err.non-static.cant.be.ref: kindname.method, getThis()\nMethodReference09.java:21:20: compiler.err.prob.found.req: (compiler.misc.invalid.mref: kindname.method, (compiler.misc.cant.apply.symbol: kindname.method, getX, compiler.misc.no.args, MethodReference09.Foo, kindname.class, MethodReference09.Foo<X>, (compiler.misc.arg.length.mismatch)))\nMethodReference09.java:22:20: compiler.err.non-static.cant.be.ref: kindname.variable, this\n3 errors\n");
        fixture("MethodReference09.java",
                "\n\n\n\n\n\n\n\n\nclass MethodReference09 {\n    interface SAM {\n       String m(Foo f);\n    }\n\n    static class Foo<X> {\n       String getX() { return null; }\n\n       Foo<X> getThis() { return this; }\n\n       static void test() {\n          SAM s1 = Foo.getThis()::getX;\n          SAM s2 = this::getX;\n       }\n    }\n}\n");
        checkCompile(true, "MethodReference09.out", "-XDrawDiagnostics", "MethodReference09.java");
    }
}
