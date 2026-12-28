// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/wildcards/neg/ParamCast.java
class Compile211fcd0c7fb1Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/wildcards/neg");
        fixture("ParamCast.out",
                "ParamCast.java:15:36: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: A<java.lang.String>, B<?,java.lang.Integer>)\n1 error\n");
        fixture("ParamCast.java",
                "\n\n\n\n\n\n\n\n\nclass A<T> {}\nclass B<S, T> extends A<T> {}\n\nclass Main {\n    void f(A<String> as) {\n        Object o = (B<?, Integer>) as;\n    }\n}\n");
        checkCompile(true, "ParamCast.out", "-XDrawDiagnostics", "ParamCast.java");
    }
}
