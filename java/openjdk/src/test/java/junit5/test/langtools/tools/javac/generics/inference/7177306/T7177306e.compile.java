// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/inference/7177306/T7177306e.java
class Compiled718f765c487Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/inference/7177306");
        fixture("T7177306e.out",
                "T7177306e.java:16:8: compiler.err.cant.apply.symbol: kindname.method, m, java.util.List<U>, java.util.List<java.util.List<?>>, kindname.class, T7177306e, (compiler.misc.inferred.do.not.conform.to.eq.bounds: java.lang.Object, compiler.misc.type.captureof: 1, ?)\n1 error\n");
        fixture("T7177306e.java",
                "\n\n\n\n\n\n\n\nimport java.util.List;\n\nclass T7177306e {\n\n    <Z, U extends List<Z>> void m(List<U> lu) { }\n\n    void test(List<List<?>> llw) {\n       m(llw);\n    }\n}\n");
        checkCompile(true, "T7177306e.out", "-XDrawDiagnostics", "T7177306e.java");
    }
}
