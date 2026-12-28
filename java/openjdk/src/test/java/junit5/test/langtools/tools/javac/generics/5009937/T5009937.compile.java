// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/5009937/T5009937.java
class Compile023e80adf2dcTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/5009937");
        fixture("T5009937.out",
                "T5009937.java:16:21: compiler.err.name.clash.same.erasure.no.hide: m(T5009937<java.lang.Integer>), T5009937.B, m(T5009937<java.lang.String>), T5009937.A\n1 error\n");
        fixture("T5009937.java",
                "\n\n\n\n\n\n\n\n\npublic class T5009937<X> {\n    static class A {\n        static void m(T5009937<String> l) {}\n    }\n\n    static class B extends A {\n        static void m(T5009937<Integer> l) {}\n    }\n}\n");
        checkCompile(true, "T5009937.out", "-XDrawDiagnostics", "T5009937.java");
    }
}
