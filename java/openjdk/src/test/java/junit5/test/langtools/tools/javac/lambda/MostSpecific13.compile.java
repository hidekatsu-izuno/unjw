// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/MostSpecific13.java
class Compile103031c79c92Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("MostSpecific13.out",
                "MostSpecific13.java:16:9: compiler.err.ref.ambiguous: m, kindname.method, <T>m(MostSpecific13.UnaryOp<T>), MostSpecific13, kindname.method, m(MostSpecific13.IntegerToNumber), MostSpecific13\nMostSpecific13.java:17:9: compiler.err.ref.ambiguous: m, kindname.method, <T>m(MostSpecific13.UnaryOp<T>), MostSpecific13, kindname.method, m(MostSpecific13.IntegerToNumber), MostSpecific13\n2 errors\n");
        fixture("MostSpecific13.java",
                "\n\n\n\n\n\nclass MostSpecific13 {\n\n    interface UnaryOp<T> { T apply(T arg); }\n    interface IntegerToNumber { Number apply(Integer arg); }\n\n    <T> void m(UnaryOp<T> f) {}\n    void m(IntegerToNumber f) {}\n\n    void test() {\n        m((Integer i) -> i); // error\n        m(this::id); // error\n    }\n\n    Integer id(Integer arg) { return arg; }\n}");
        checkCompile(true, "MostSpecific13.out", "-XDrawDiagnostics", "MostSpecific13.java");
    }
}
