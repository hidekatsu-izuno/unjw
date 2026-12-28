// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/methodReference/MethodRefNewInnerRawTest.java
class Compilecfef1dc9744bTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda/methodReference");
        fixture("MethodRefNewInnerRawTest.out",
                "MethodRefNewInnerRawTest.java:16:55: compiler.warn.prob.found.req: (compiler.misc.unchecked.assign), MethodRefNewInnerRawTest.Inner1, MethodRefNewInnerRawTest<T>.Inner1\nMethodRefNewInnerRawTest.java:17:63: compiler.warn.prob.found.req: (compiler.misc.unchecked.assign), MethodRefNewInnerRawTest.Inner2, MethodRefNewInnerRawTest<T>.Inner2<java.lang.String>\n- compiler.err.warnings.and.werror\n1 error\n2 warnings\n");
        fixture("MethodRefNewInnerRawTest.java",
                "\n\n\n\n\n\n\nimport java.util.function.*;\n\nclass MethodRefNewInnerRawTest<T> {\n    class Inner1 {}\n    class Inner2<U> {}\n\n    Supplier<MethodRefNewInnerRawTest.Inner1> s1 = MethodRefNewInnerRawTest.Inner1::new;\n    Supplier<MethodRefNewInnerRawTest.Inner2> s2 = MethodRefNewInnerRawTest.Inner2::new;\n    Supplier<MethodRefNewInnerRawTest<T>.Inner1> s3 = MethodRefNewInnerRawTest.Inner1::new;\n    Supplier<MethodRefNewInnerRawTest<T>.Inner2<String>> s4 = MethodRefNewInnerRawTest.Inner2::new;\n\n    static class Outer {\n        class Inner3<U> {}\n\n        Supplier<Outer.Inner3<String>> s5 = Outer.Inner3::new;\n    }\n}\n");
        checkCompile(true, "MethodRefNewInnerRawTest.out", "-Werror", "-Xlint:unchecked", "-XDrawDiagnostics", "MethodRefNewInnerRawTest.java");
    }
}
