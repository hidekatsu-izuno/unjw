// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/MostSpecific28.java
class Compile96938c393c9aTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("MostSpecific28.out",
                "MostSpecific28.java:16:9: compiler.err.ref.ambiguous: m1, kindname.method, m1(MostSpecific28.Pred<? super java.lang.Integer>), MostSpecific28, kindname.method, m1(MostSpecific28.Fun<java.lang.Number,java.lang.Boolean>), MostSpecific28\n1 error\n");
        fixture("MostSpecific28.java",
                "\n\n\n\n\n\nclass MostSpecific28 {\n\n    interface Pred<T> { boolean test(T arg); }\n    interface Fun<T,R> { R apply(T arg); }\n\n    static void m1(Pred<? super Integer> f) {}\n    static void m1(Fun<Number, Boolean> f) {}\n\n    void test() {\n        m1((Number n) -> true);\n    }\n\n}\n");
        checkCompile(true, "MostSpecific28.out", "-XDrawDiagnostics", "MostSpecific28.java");
    }
}
