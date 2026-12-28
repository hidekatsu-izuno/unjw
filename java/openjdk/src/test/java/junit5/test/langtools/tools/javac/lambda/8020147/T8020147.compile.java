// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/8020147/T8020147.java
class Compile325b2f3a652fTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda/8020147");
        fixture("T8020147.out",
                "T8020147.java:16:23: compiler.warn.redundant.cast: java.lang.String\nT8020147.java:17:23: compiler.warn.redundant.cast: java.lang.String\n- compiler.err.warnings.and.werror\n1 error\n2 warnings\n");
        fixture("T8020147.java",
                "\n\n\n\n\n\nclass T8020147 {\n    interface Function<X, Y> {\n        Y apply(X x);\n    }\n\n    <T> void g(Function<String, T> f) { }\n    <U> String m(U u, Function<U, U> fuu) { return null; }\n\n    void test() {\n        g(x->m(\"\", i->(String)i));\n        g(x->m(\"\", i->(String)x));\n    }\n}\n");
        checkCompile(true, "T8020147.out", "-Werror", "-Xlint:cast", "-XDrawDiagnostics", "T8020147.java");
    }
}
