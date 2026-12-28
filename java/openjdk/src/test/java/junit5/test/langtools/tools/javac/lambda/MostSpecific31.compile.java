// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/MostSpecific31.java
class Compile7129c05ced7fTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("MostSpecific31.out",
                "MostSpecific31.java:18:9: compiler.err.ref.ambiguous: m1, kindname.method, m1(MostSpecific31.Pred<? super java.lang.Number>), MostSpecific31, kindname.method, m1(MostSpecific31.Fun<java.lang.Integer,java.lang.Boolean>), MostSpecific31\n1 error\n");
        fixture("MostSpecific31.java",
                "\n\n\n\n\n\nclass MostSpecific31 {\n\n    interface Pred<T> { boolean test(T arg); }\n    interface Fun<T,R> { R apply(T arg); }\n\n    static void m1(Pred<? super Number> f) {}\n    static void m1(Fun<Integer, Boolean> f) {}\n\n    static boolean foo(Object arg) { return false; }\n\n    void test() {\n        m1(MostSpecific31::foo);\n    }\n\n}\n");
        checkCompile(true, "MostSpecific31.out", "-XDrawDiagnostics", "MostSpecific31.java");
    }
}
