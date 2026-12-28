// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/inference/CaptureUpperBoundDeref.java
class Compile61b32d502ccbTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/inference");
        fixture("CaptureUpperBoundDeref.out",
                "CaptureUpperBoundDeref.java:20:19: compiler.err.cant.resolve.location.args: kindname.method, substring, , int, (compiler.misc.location: kindname.class, java.lang.Object, null)\n1 error\n");
        fixture("CaptureUpperBoundDeref.java",
                "\n\n\n\n\n\n\n\nclass CaptureUpperBoundDeref {\n\n    interface Wrapper<T> {\n        I<T> get();\n    }\n\n    interface I<T> {}\n\n    <T> T m(I<? super T> arg) { return null; }\n\n    void test(Wrapper<? super String> w) {\n        m(w.get()).substring(0);\n    }\n}");
        checkCompile(true, "CaptureUpperBoundDeref.out", "-XDrawDiagnostics", "CaptureUpperBoundDeref.java");
    }
}
