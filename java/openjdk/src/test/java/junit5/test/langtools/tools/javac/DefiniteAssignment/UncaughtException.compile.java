// OpenJDK 25 compiler fixture: test/langtools/tools/javac/DefiniteAssignment/UncaughtException.java
class Compile5f8cf6b9659cTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/DefiniteAssignment");
        fixture("UncaughtException.out",
                "UncaughtException.java:20:1: compiler.err.override.meth.doesnt.throw: (compiler.misc.cant.implement: throwCheckedException(), A, throwCheckedException(), I), java.lang.Throwable\n1 error\n");
        fixture("UncaughtException.java",
                "\n\n\n\n\n\n\n\n\ninterface I {\n    void throwCheckedException ();\n}\n\nclass A {\n    public void throwCheckedException () throws Throwable {\n        throw new Throwable();\n    }\n}\n\nclass B extends A implements I {\n}\n\npublic class UncaughtException {\n}\n");
        checkCompile(true, "UncaughtException.out", "-XDrawDiagnostics", "UncaughtException.java");
    }
}
