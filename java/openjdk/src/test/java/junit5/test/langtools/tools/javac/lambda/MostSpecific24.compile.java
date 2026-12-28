// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/MostSpecific24.java
class Compile4cb972d00935Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("MostSpecific24.out",
                "MostSpecific24.java:17:9: compiler.err.ref.ambiguous: m1, kindname.method, <T>m1(MostSpecific24.F1<T>), MostSpecific24, kindname.method, m1(MostSpecific24.F2), MostSpecific24\n1 error\n");
        fixture("MostSpecific24.java",
                "\n\n\n\n\n\nclass MostSpecific24 {\n    interface F1<T> { <X> Object apply(Class<T> arg); }\n    interface F2 { <Y> String apply(Class<Y> arg); }\n\n    static <T> T m1(F1<T> f) { return null; }\n    static Object m1(F2 f) { return null; }\n\n    static String foo(Object in) { return \"a\"; }\n\n    void test() {\n        m1(MostSpecific24::foo);\n    }\n\n}");
        checkCompile(true, "MostSpecific24.out", "-XDrawDiagnostics", "MostSpecific24.java");
    }
}
