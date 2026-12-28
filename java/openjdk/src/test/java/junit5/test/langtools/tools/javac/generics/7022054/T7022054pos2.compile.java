// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/7022054/T7022054pos2.java
class Compilecb0b19cbcd46Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/7022054");
        fixture("T7022054pos2.out",
                "T7022054pos2.java:15:32: compiler.err.name.clash.same.erasure.no.hide: <X>m(java.lang.String), T7022054pos2.B, m(java.lang.String), T7022054pos2.A\n1 error\n");
        fixture("T7022054pos2.java",
                "\n\n\n\n\n\n\n\n\nclass T7022054pos2 {\n    static class A {\n        static A m(String s) { return null; }\n    }\n    static class B extends A {\n        static <X extends B> X m(String s) { return null; }\n    }\n}\n");
        checkCompile(true, "T7022054pos2.out", "-XDrawDiagnostics", "T7022054pos2.java");
    }
}
