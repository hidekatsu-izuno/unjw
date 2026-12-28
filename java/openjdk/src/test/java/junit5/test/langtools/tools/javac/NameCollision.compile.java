// OpenJDK 25 compiler fixture: test/langtools/tools/javac/NameCollision.java
class Compilec044c83b7d50Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("NameCollision.out",
                "NameCollision.java:13:31: compiler.err.intf.expected.here\nNameCollision.java:13:5: compiler.err.cyclic.inheritance: NameCollision.Runnable\n2 errors\n");
        fixture("NameCollision.java",
                "\n\n\n\n\n\n\n\n\n// The test fails if the compiler crashes.\n\npublic class NameCollision {\n    class Runnable implements Runnable { } // ERROR\n}\n");
        checkCompile(true, "NameCollision.out", "-XDrawDiagnostics", "NameCollision.java");
    }
}
