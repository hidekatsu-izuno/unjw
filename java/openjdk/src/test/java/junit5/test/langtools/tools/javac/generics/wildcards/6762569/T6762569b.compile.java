// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/wildcards/6762569/T6762569b.java
class Compile18fa7ee2bc34Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/wildcards/6762569");
        fixture("T6762569b.out",
                "T6762569b.java:13:9: compiler.err.cant.apply.symbol: kindname.method, m, T,java.util.List<? super java.util.List<T>>, java.lang.String,java.util.List<compiler.misc.type.captureof: 1, ? super java.util.List<? extends java.lang.Number>>, kindname.class, T6762569b, (compiler.misc.incompatible.bounds: T, (compiler.misc.upper.bounds: java.lang.Number,java.lang.Object), (compiler.misc.lower.bounds: java.lang.String))\n1 error\n");
        fixture("T6762569b.java",
                "\n\n\n\n\n\nimport java.util.*;\n\nclass T6762569b {\n    <T> void m(T t, List<? super List<T>> list) {}\n\n    void test(List<? super List<? extends Number>> list) {\n        m(\"\", list);\n    }\n}\n");
        checkCompile(true, "T6762569b.out", "-XDrawDiagnostics", "T6762569b.java");
    }
}
