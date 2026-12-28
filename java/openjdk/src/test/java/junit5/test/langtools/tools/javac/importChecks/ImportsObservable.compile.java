// OpenJDK 25 compiler fixture: test/langtools/tools/javac/importChecks/ImportsObservable.java
class Compile6bccc1591e5fTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/importChecks");
        fixture("ImportsObservable.java",
                "\n\n\n\n\n\n\n\nimport javax.*;\nimport javax.swing.*;\npublic class ImportsObservable {\n}\n");
        fixture("ImportsObservable.out",
                "ImportsObservable.java:9:8: compiler.err.doesnt.exist: javax\n1 error\n");
        checkCompile(false, null, "--release", "8", "ImportsObservable.java");
        checkCompile(true, "ImportsObservable.out", "-XDrawDiagnostics", "ImportsObservable.java");
    }
}
