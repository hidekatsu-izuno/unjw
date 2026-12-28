// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/MostSpecific21.java
class Compile5771c974e4d6Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("MostSpecific21.out",
                "MostSpecific21.java:17:9: compiler.err.ref.ambiguous: m1, kindname.method, <T>m1(MostSpecific21.F1<T>), MostSpecific21, kindname.method, m1(MostSpecific21.F2), MostSpecific21\n1 error\n");
        fixture("MostSpecific21.java",
                "\n\n\n\n\n\nclass MostSpecific21 {\n    interface F1<T> { <X extends T> Object apply(T arg); }\n    interface F2 { <Y extends Number> String apply(Integer arg); }\n\n    static <T> T m1(F1<T> f) { return null; }\n    static Object m1(F2 f) { return null; }\n\n    static String foo(Object in) { return \"a\"; }\n\n    void test() {\n        m1(MostSpecific21::foo);\n    }\n\n}");
        checkCompile(true, "MostSpecific21.out", "-XDrawDiagnostics", "MostSpecific21.java");
    }
}
