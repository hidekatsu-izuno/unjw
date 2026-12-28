// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/7022054/T7022054neg1.java
class Compileb014f616f327Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/7022054");
        fixture("T7022054neg1.out",
                "T7022054neg1.java:15:30: compiler.err.name.clash.same.erasure.no.override: m, X, T7022054neg1.B, m, java.lang.String, T7022054neg1.A\n1 error\n");
        fixture("T7022054neg1.java",
                "\n\n\n\n\n\n\n\n\nclass T7022054neg1 {\n    static class A {\n        A m(String s) { return null; }\n    }\n    static class B extends A {\n        <X extends String> A m(X s) { return null; }\n    }\n}\n");
        checkCompile(true, "T7022054neg1.out", "-XDrawDiagnostics", "T7022054neg1.java");
    }
}
