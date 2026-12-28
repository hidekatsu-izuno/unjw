// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/8020843/T8020843a.java
class Compile17ceb5a5b642Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda/8020843");
        fixture("T8020843a.out",
                "T8020843a.java:14:34: compiler.err.prob.found.req: (compiler.misc.invalid.mref: kindname.method, (compiler.misc.report.access: clone(), protected, java.lang.Object))\n1 error\n");
        fixture("T8020843a.java",
                "\n\n\n\n\n\n\nclass T8020843a {\n    interface Function<X, Y> {\n        Y m(X x);\n    }\n\n    <T> void test(T t) {\n        Function<T, Object> ss = T::clone;\n    }\n}\n");
        checkCompile(true, "T8020843a.out", "-XDrawDiagnostics", "T8020843a.java");
    }
}
