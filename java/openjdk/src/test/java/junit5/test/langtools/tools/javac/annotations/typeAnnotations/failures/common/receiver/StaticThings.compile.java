// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/typeAnnotations/failures/common/receiver/StaticThings.java
class Compile08954f132a8fTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/typeAnnotations/failures/common/receiver");
        fixture("StaticThings.out",
                "StaticThings.java:10:26: compiler.err.non-static.cant.be.ref: kindname.variable, this\nStaticThings.java:13:28: compiler.err.non-static.cant.be.ref: kindname.variable, this\nStaticThings.java:29:32: compiler.err.non-static.cant.be.ref: kindname.variable, this\nStaticThings.java:31:37: compiler.err.non-static.cant.be.ref: kindname.variable, this\n4 errors\n");
        fixture("StaticThings.java",
                "\n\n\n\n\n\n\nclass Test {\n  // bad\n  static void test1(Test this) {}\n\n  // bad\n  static Object test2(Test this) { return null; }\n\n  class Nested1 {\n    // good\n    void test3a(Nested1 this) {}\n    // good\n    void test3b(Test.Nested1 this) {}\n    // No static methods\n    // static void test3c(Nested1 this) {}\n  }\n  static class Nested2 {\n    // good\n    void test4a(Nested2 this) {}\n    // good\n    void test4b(Test.Nested2 this) {}\n    // bad\n    static void test4c(Nested2 this) {}\n    // bad\n    static void test4d(Test.Nested2 this) {}\n  }\n}\n");
        checkCompile(true, "StaticThings.out", "-XDrawDiagnostics", "StaticThings.java");
    }
}
