// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/6476118/T6476118b.java
class Compile801404c1e507Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/6476118");
        fixture("T6476118b.out",
                "T6476118b.java:12:20: compiler.err.name.clash.same.erasure.no.override.1: class, B, compareTo, T6476118b.B, java.lang.Comparable, compareTo, java.lang.Object, T6476118b\n1 error\n");
        fixture("T6476118b.java",
                "\n\n\n\n\n\n\nclass T6476118b {\n    public final int compareTo(Object o) { return 0; }\n\n    static class B extends T6476118b implements Comparable<B> {\n        public int compareTo(B b){ return 0; }\n    }\n}\n");
        checkCompile(true, "T6476118b.out", "-XDrawDiagnostics", "T6476118b.java");
    }
}
