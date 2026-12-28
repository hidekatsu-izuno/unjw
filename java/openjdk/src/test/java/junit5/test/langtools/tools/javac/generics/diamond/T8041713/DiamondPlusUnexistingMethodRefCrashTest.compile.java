// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/diamond/T8041713/DiamondPlusUnexistingMethodRefCrashTest.java
class Compile092ac2568a83Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/diamond/T8041713");
        fixture("DiamondPlusUnexistingMethodRefCrashTest.out",
                "DiamondPlusUnexistingMethodRefCrashTest.java:10:55: compiler.err.invalid.mref: kindname.method, (compiler.misc.cant.resolve.location.args: kindname.method, doNotExists, , , (compiler.misc.location: kindname.class, DiamondPlusUnexistingMethodRefCrashTest, null))\n1 error\n");
        fixture("DiamondPlusUnexistingMethodRefCrashTest.java",
                "\n\n\n\n\n\n\npublic class DiamondPlusUnexistingMethodRefCrashTest<T> {\n    DiamondPlusUnexistingMethodRefCrashTest<String> m =\n        new DiamondPlusUnexistingMethodRefCrashTest<>(DiamondPlusUnexistingMethodRefCrashTest::doNotExists);\n}\n");
        checkCompile(true, "DiamondPlusUnexistingMethodRefCrashTest.out", "-XDrawDiagnostics", "DiamondPlusUnexistingMethodRefCrashTest.java");
    }
}
