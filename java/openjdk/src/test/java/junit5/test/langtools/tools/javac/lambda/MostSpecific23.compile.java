// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/MostSpecific23.java
class Compile90a5c65cee24Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("MostSpecific23.out",
                "MostSpecific23.java:17:9: compiler.err.ref.ambiguous: m1, kindname.method, <T>m1(MostSpecific23.F1<T>), MostSpecific23, kindname.method, m1(MostSpecific23.F2), MostSpecific23\n1 error\n");
        fixture("MostSpecific23.java",
                "\n\n\n\n\n\nclass MostSpecific23 {\n    interface F1<T> { <X extends T> Object apply(Integer arg); }\n    interface F2 { <Y extends Class<Y>> String apply(Integer arg); }\n\n    static <T> T m1(F1<T> f) { return null; }\n    static Object m1(F2 f) { return null; }\n\n    static String foo(Object in) { return \"a\"; }\n\n    void test() {\n        m1(MostSpecific23::foo);\n    }\n\n}");
        checkCompile(true, "MostSpecific23.out", "-XDrawDiagnostics", "MostSpecific23.java");
    }
}
