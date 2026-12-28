// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/MostSpecific26.java
class Compile5f138f04a1c1Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("MostSpecific26.out",
                "MostSpecific26.java:17:9: compiler.err.ref.ambiguous: m1, kindname.method, <T>m1(MostSpecific26.F1<T>), MostSpecific26, kindname.method, m1(MostSpecific26.F2), MostSpecific26\n1 error\n");
        fixture("MostSpecific26.java",
                "\n\n\n\n\n\nclass MostSpecific26 {\n    interface F1<T> { <X extends Iterable<T> & Runnable> Object apply(T arg); }\n    interface F2 { <Y extends Iterable<Number> & Runnable> String apply(Integer arg); }\n\n    static <T> T m1(F1<T> f) { return null; }\n    static Object m1(F2 f) { return null; }\n\n    static String foo(Object in) { return \"a\"; }\n\n    void test() {\n        m1(MostSpecific26::foo);\n    }\n\n}");
        checkCompile(true, "MostSpecific26.out", "-XDrawDiagnostics", "MostSpecific26.java");
    }
}
