// OpenJDK 25 compiler fixture: test/langtools/tools/javac/importChecks/NoImportedNoClasses.java
class Compile6607eb9e59faTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/importChecks");
        fixture("NoImportedNoClasses.out",
                "NoImportedNoClasses.java:10:1: compiler.err.cant.resolve.location: kindname.static, UNKNOWN, null, null, (compiler.misc.location: kindname.interface, java.lang.Runnable, null)\n1 error");
        fixture("NoImportedNoClasses.java",
                "\n\n\n\n\n\n\n\n\nimport static java.lang.Runnable.UNKNOWN;\n");
        checkCompile(true, "NoImportedNoClasses.out", "-XDrawDiagnostics", "NoImportedNoClasses.java");
    }
}
