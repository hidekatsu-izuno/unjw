// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/MostSpecific19.java
class Compile04226505c53dTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("MostSpecific19.out",
                "MostSpecific19.java:17:9: compiler.err.ref.ambiguous: m1, kindname.method, m1(MostSpecific19.F1), MostSpecific19, kindname.method, m1(MostSpecific19.F2), MostSpecific19\n1 error\n");
        fixture("MostSpecific19.java",
                "\n\n\n\n\n\nclass MostSpecific19 {\n    interface F1 { <X extends Number> Object apply(X arg); }\n    interface F2 { <Y extends Integer> String apply(Y arg); }\n\n    static void m1(F1 f) {}\n    static void m1(F2 f) {}\n\n    static String foo(Object in) { return \"a\"; }\n\n    void test() {\n        m1(MostSpecific19::foo);\n    }\n\n}");
        checkCompile(true, "MostSpecific19.out", "-XDrawDiagnostics", "MostSpecific19.java");
    }
}
