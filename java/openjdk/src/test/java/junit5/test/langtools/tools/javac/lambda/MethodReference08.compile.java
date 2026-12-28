// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/MethodReference08.java
class Compile4e0aae9a5654Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("MethodReference08.java",
                "\n\n\n\n\n\n\n\n\n\n\nclass MethodReference08 {\n    interface SAM {\n       String m(Foo f);\n    }\n\n    static class Foo<X> {\n       String getX() { return null; }\n\n       static void test() {\n          SAM s = Foo::getX;\n       }\n    }\n}\n");
        fixture("MethodReference08.out",
                "MethodReference08.java:14:17: compiler.warn.raw.class.use: MethodReference08.Foo, MethodReference08.Foo<X>\nMethodReference08.java:21:19: compiler.warn.raw.class.use: MethodReference08.Foo, MethodReference08.Foo<X>\n- compiler.err.warnings.and.werror\n1 error\n2 warnings\n");
        checkCompile(false, null, "MethodReference08.java");
        checkCompile(true, "MethodReference08.out", "-Werror", "-Xlint:rawtypes", "-XDrawDiagnostics", "MethodReference08.java");
    }
}
