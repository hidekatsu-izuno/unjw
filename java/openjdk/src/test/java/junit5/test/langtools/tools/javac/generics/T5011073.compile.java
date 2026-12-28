// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/T5011073.java
class Compile947d83f8ec3bTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics");
        fixture("T5011073.out",
                "T5011073.java:15:9: compiler.err.cant.apply.symbol: kindname.method, f, java.util.Set<java.lang.String>,java.lang.Class<java.lang.String>, java.util.Set<java.lang.Integer>,java.lang.Class, kindname.class, T5011073, (compiler.misc.no.conforming.assignment.exists: (compiler.misc.inconvertible.types: java.util.Set<java.lang.Integer>, java.util.Set<java.lang.String>))\n1 error\n");
        fixture("T5011073.java",
                "\n\n\n\n\n\n\n\n\nimport java.util.*;\nclass T5011073 {\n    static void f(Set<String> s, Class<String> c) {}\n\n    static void g(Set<Integer> s, Class c) {\n        f(s, c);\n    }\n}\n");
        checkCompile(true, "T5011073.out", "-XDrawDiagnostics", "T5011073.java");
    }
}
