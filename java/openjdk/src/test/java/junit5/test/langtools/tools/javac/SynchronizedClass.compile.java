// OpenJDK 25 compiler fixture: test/langtools/tools/javac/SynchronizedClass.java
class Compile90845d4b4725Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("SynchronizedClass.out",
                "SynchronizedClass.java:9:21: compiler.err.mod.not.allowed.here: synchronized\n1 error\n");
        fixture("SynchronizedClass.java",
                "\n\n\n\n\n\n\n\npublic synchronized class SynchronizedClass { } // ERROR\n");
        checkCompile(true, "SynchronizedClass.out", "-XDrawDiagnostics", "SynchronizedClass.java");
    }
}
