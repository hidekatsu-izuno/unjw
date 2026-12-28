// OpenJDK 25 compiler fixture: test/langtools/tools/javac/OverrideChecks/ThrowsConflict.java
class Compile051609363c29Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/OverrideChecks");
        fixture("ThrowsConflict.out",
                "ThrowsConflict.java:20:1: compiler.err.override.meth.doesnt.throw: (compiler.misc.cant.implement: method(), A, method(), I), java.lang.Exception\n1 error\n");
        fixture("ThrowsConflict.java",
                "\n\n\n\n\n\n\n\n\ninterface I {\n    void method();\n}\n\nclass A {\n    public void method() throws Exception {\n    }\n}\n\npublic\nclass ThrowsConflict extends A implements I {\n}\n");
        checkCompile(true, "ThrowsConflict.out", "-XDrawDiagnostics", "ThrowsConflict.java");
    }
}
