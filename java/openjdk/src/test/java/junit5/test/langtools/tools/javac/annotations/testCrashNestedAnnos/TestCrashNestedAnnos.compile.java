// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/testCrashNestedAnnos/TestCrashNestedAnnos.java
class Compile26624dc824e4Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/testCrashNestedAnnos");
        fixture("TestCrashNestedAnnos.out",
                "TestCrashNestedAnnos.java:9:6: compiler.err.cant.resolve.location: kindname.class, A, , , (compiler.misc.location: kindname.class, TestCrashNestedAnnos, null)\nTestCrashNestedAnnos.java:9:9: compiler.err.cant.resolve.location: kindname.class, A1, , , (compiler.misc.location: kindname.class, TestCrashNestedAnnos, null)\nTestCrashNestedAnnos.java:10:6: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: B, java.lang.annotation.Annotation)\n3 errors\n");
        fixture("TestCrashNestedAnnos.java",
                "\n\n\n\n\n\npublic class TestCrashNestedAnnos {\n    // A and B are not annotation types\n    @A(@A1()) int foo() {}\n    @B(@B1()) int bar() {}\n}\n\nclass B {}\nclass B1 {}\n");
        checkCompile(true, "TestCrashNestedAnnos.out", "-XDrawDiagnostics", "TestCrashNestedAnnos.java");
    }
}
