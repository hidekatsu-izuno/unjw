// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/inference/6718364/T6718364.java
class Compile888666a1e1d1Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/inference/6718364");
        fixture("T6718364.out",
                "T6718364.java:13:10: compiler.warn.unchecked.meth.invocation.applied: kindname.method, m, T6718364.X<T>,T, T6718364.X<T6718364.X<java.lang.Integer>>,T6718364.X, kindname.class, T6718364\nT6718364.java:13:32: compiler.warn.prob.found.req: (compiler.misc.unchecked.assign), T6718364.X, T\n2 warnings\n");
        fixture("T6718364.java",
                "\n\n\n\n\n\nclass T6718364 {\n    class X<T> {}\n\n    public <T> void m(X<T> x, T t) {}\n\n    public void test() {\n        m(new X<X<Integer>>(), new X());\n    }\n}\n");
        checkCompile(false, "T6718364.out", "-XDrawDiagnostics", "-Xlint:unchecked", "T6718364.java");
    }
}
