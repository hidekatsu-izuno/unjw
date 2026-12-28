// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/7022054/T7022054pos1.java
class Compileab69179c722aTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/7022054");
        fixture("T7022054pos1.out",
                "T7022054pos1.java:16:25: compiler.err.name.clash.same.erasure.no.override: m, java.lang.String, T7022054pos1.B, m, java.lang.String, T7022054pos1.A\n1 error\n");
        fixture("T7022054pos1.java",
                "\n\n\n\n\n\n\n\n\n\nclass T7022054pos1 {\n    static class A {\n        A m(String s) { return null; }\n    }\n    static class B extends A {\n        <X extends B> X m(String s) { return null; }\n    }\n}\n");
        checkCompile(true, "T7022054pos1.out", "-XDrawDiagnostics", "T7022054pos1.java");
    }
}
