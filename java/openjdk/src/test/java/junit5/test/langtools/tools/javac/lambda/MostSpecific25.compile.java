// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/MostSpecific25.java
class Compile27987a8f6434Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("MostSpecific25.out",
                "MostSpecific25.java:17:9: compiler.err.ref.ambiguous: m1, kindname.method, <T>m1(MostSpecific25.F1<T>), MostSpecific25, kindname.method, m1(MostSpecific25.F2), MostSpecific25\n1 error\n");
        fixture("MostSpecific25.java",
                "\n\n\n\n\n\nclass MostSpecific25 {\n    interface F1<T> { <X> T apply(Integer arg); }\n    interface F2 { <Y> Class<? super Y> apply(Integer arg); }\n\n    static <T> T m1(F1<T> f) { return null; }\n    static Object m1(F2 f) { return null; }\n\n    static Class<Object> foo(Object in) { return Object.class; }\n\n    void test() {\n        m1(MostSpecific25::foo);\n    }\n\n}");
        checkCompile(true, "MostSpecific25.out", "-XDrawDiagnostics", "MostSpecific25.java");
    }
}
