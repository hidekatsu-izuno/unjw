// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/6476118/T6476118a.java
class Compile5995e94cb23bTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/6476118");
        fixture("T6476118a.out",
                "T6476118a.java:14:20: compiler.err.name.clash.same.erasure.no.override.1: class, B, compareTo, T6476118a.B, java.lang.Comparable, compareTo, java.lang.Object, T6476118a.A\n1 error\n");
        fixture("T6476118a.java",
                "\n\n\n\n\n\n\nclass T6476118a {\n    static class A {\n        public int compareTo(Object o) { return 0; }\n    }\n\n    static class B extends A implements Comparable<B>{\n        public int compareTo(B b){ return 0; }\n    }\n}\n");
        checkCompile(true, "T6476118a.out", "-XDrawDiagnostics", "T6476118a.java");
    }
}
