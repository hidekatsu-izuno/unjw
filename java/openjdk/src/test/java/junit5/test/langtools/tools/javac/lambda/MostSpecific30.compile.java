// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/MostSpecific30.java
class Compile9ae3f9103566Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("MostSpecific30.out",
                "MostSpecific30.java:16:9: compiler.err.ref.ambiguous: m1, kindname.method, m1(MostSpecific30.Pred<? extends java.lang.Integer>), MostSpecific30, kindname.method, m1(MostSpecific30.Fun<java.lang.Integer,java.lang.Boolean>), MostSpecific30\n1 error\n");
        fixture("MostSpecific30.java",
                "\n\n\n\n\n\nclass MostSpecific30 {\n\n    interface Pred<T> { boolean test(T arg); }\n    interface Fun<T,R> { R apply(T arg); }\n\n    static void m1(Pred<? extends Integer> f) {}\n    static void m1(Fun<Integer, Boolean> f) {}\n\n    void test() {\n        m1((Integer n) -> true);\n    }\n\n}\n");
        checkCompile(true, "MostSpecific30.out", "-XDrawDiagnostics", "MostSpecific30.java");
    }
}
