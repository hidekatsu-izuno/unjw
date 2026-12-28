// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/Covar3.java
class Compileeb5f41f15e97Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics");
        fixture("Covar3.out",
                "Covar3.java:19:10: compiler.err.ref.ambiguous: f, kindname.method, f(T), covar3.Test3, kindname.method, f(java.lang.String), covar3.Test3\n1 error\n");
        fixture("Covar3.java",
                "\n\n\n\n\n\n\n\n\npackage covar3;\n\ninterface Test3<T> {\n    void f(     T f);\n    void f(String f);\n}\n\nclass T {\n    void f(Test3<String> x) {\n        x.f(\"\");\n    }\n}\n");
        checkCompile(true, "Covar3.out", "-XDrawDiagnostics", "Covar3.java");
    }
}
