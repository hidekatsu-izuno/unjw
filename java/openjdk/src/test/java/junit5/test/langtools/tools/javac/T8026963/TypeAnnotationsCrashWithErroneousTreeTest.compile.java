// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T8026963/TypeAnnotationsCrashWithErroneousTreeTest.java
class Compile3c7974d05898Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/T8026963");
        fixture("TypeAnnotationsCrashWithErroneousTreeTest.out",
                "TypeAnnotationsCrashWithErroneousTreeTest.java:9:20: compiler.err.illegal.start.of.type\n1 error\n");
        fixture("TypeAnnotationsCrashWithErroneousTreeTest.java",
                "\n\n\n\n\n\n\npublic class TypeAnnotationsCrashWithErroneousTreeTest {\n    private void t(this) {}\n}\n");
        checkCompile(true, "TypeAnnotationsCrashWithErroneousTreeTest.out", "-XDrawDiagnostics", "--should-stop=at=FLOW", "TypeAnnotationsCrashWithErroneousTreeTest.java");
    }
}
