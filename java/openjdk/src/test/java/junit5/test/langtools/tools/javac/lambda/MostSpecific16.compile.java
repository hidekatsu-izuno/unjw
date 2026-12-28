// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/MostSpecific16.java
class Compile1b8309a71a6aTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("MostSpecific16.out",
                "MostSpecific16.java:17:9: compiler.err.ref.ambiguous: m1, kindname.method, m1(MostSpecific16.F1), MostSpecific16, kindname.method, m1(MostSpecific16.F2), MostSpecific16\n1 error\n");
        fixture("MostSpecific16.java",
                "\n\n\n\n\n\nclass MostSpecific16 {\n    interface F1 { <X> Object apply(Object arg); }\n    interface F2 { String apply(Object arg); }\n\n    static void m1(F1 f) {}\n    static void m1(F2 f) {}\n\n    static String foo(Object in) { return \"a\"; }\n\n    void test() {\n        m1(MostSpecific16::foo);\n    }\n\n}");
        checkCompile(true, "MostSpecific16.out", "-XDrawDiagnostics", "MostSpecific16.java");
    }
}
