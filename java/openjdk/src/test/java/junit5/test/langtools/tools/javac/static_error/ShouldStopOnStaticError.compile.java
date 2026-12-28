// OpenJDK 25 compiler fixture: test/langtools/tools/javac/static_error/ShouldStopOnStaticError.java
class Compile63973d57577dTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/static_error");
        fixture("ShouldStopOnStaticError.out",
                "ShouldStopOnStaticError.java:10:9: compiler.err.non-static.cant.be.ref: kindname.method, test1(double)\nShouldStopOnStaticError.java:11:9: compiler.err.non-static.cant.be.ref: kindname.method, test2(java.lang.Number)\n2 errors\n");
        fixture("ShouldStopOnStaticError.java",
                "\n\n\n\n\n\n\npublic class ShouldStopOnStaticError {\n    static void foo() {\n        test1(5.0);\n        test2((Double)5.0);\n    }\n\n    void test1(double d) {}\n    void test1(Double d) {}\n\n    void test2(Number n) {}\n    static void test2(Double... d) {}\n}\n");
        checkCompile(true, "ShouldStopOnStaticError.out", "-XDrawDiagnostics", "ShouldStopOnStaticError.java");
    }
}
