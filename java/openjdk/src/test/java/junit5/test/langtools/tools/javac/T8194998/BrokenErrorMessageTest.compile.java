// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T8194998/BrokenErrorMessageTest.java
class Compile9e75cc6d311cTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/T8194998");
        fixture("BrokenErrorMessageTest.out",
                "BrokenErrorMessageTest.java:13:26: compiler.err.invalid.mref: kindname.method, (compiler.misc.cant.resolve.args: kindname.method, test, , )\n1 error\n");
        fixture("BrokenErrorMessageTest.java",
                "\n\n\n\n\n\n\nclass BrokenErrorMessageTest {\n    void foo() {\n        // there is no error in this case but it is an interesting test, ::test is a member of I so this is acceptable\n        Runnable test1 = ((I)(new I() {}))::test;\n        // ::test is not a member of any subclass of I as it is private\n        Runnable test2 = ((new I() {}))::test;\n    }\n\n    interface I {\n        private void test() {}\n    }\n}\n");
        checkCompile(true, "BrokenErrorMessageTest.out", "-XDrawDiagnostics", "BrokenErrorMessageTest.java");
    }
}
