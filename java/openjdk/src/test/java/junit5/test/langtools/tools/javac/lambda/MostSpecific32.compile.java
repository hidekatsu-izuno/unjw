// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/MostSpecific32.java
class Compiled2ab4a0ebc42Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("MostSpecific32.out",
                "MostSpecific32.java:19:9: compiler.err.ref.ambiguous: m1, kindname.method, m1(MostSpecific32.F1<? extends java.lang.Number>), MostSpecific32, kindname.method, m1(MostSpecific32.F2<? extends java.lang.Number>), MostSpecific32\n1 error\n");
        fixture("MostSpecific32.java",
                "\n\n\n\n\n\nclass MostSpecific32 {\n\n    interface A<T> {}\n    interface B<T> extends A<T> {}\n\n    interface F1<S> { A<S> apply(); }\n    interface F2<S> { B<S> apply(); }\n\n    static void m1(F1<? extends Number> f1) {}\n    static void m1(F2<? extends Number> f2) {}\n\n    void test() {\n        m1(() -> null); // B<CAP ext Number> </: A<Number>\n    }\n\n}\n");
        checkCompile(true, "MostSpecific32.out", "-XDrawDiagnostics", "MostSpecific32.java");
    }
}
