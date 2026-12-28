// OpenJDK 25 compiler fixture: test/langtools/tools/javac/recovery/T8337976.java
class Compilebcbf6d522878Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/recovery");
        fixture("T8337976.out",
                "T8337976.java:8:5: compiler.err.statement.not.expected\nT8337976.java:9:5: compiler.err.statement.not.expected\nT8337976.java:8:27: compiler.err.cant.resolve.location: kindname.class, undefined, , , (compiler.misc.location: kindname.class, T8337976, null)\nT8337976.java:9:17: compiler.err.cant.resolve.location: kindname.class, undefined, , , (compiler.misc.location: kindname.class, T8337976, null)\n4 errors\n");
        fixture("T8337976.java",
                "\n\n\n\n\n\npublic class T8337976 {\n    switch (0) { default: undefined u;}\n    if (true) { undefined u; }\n}\n");
        checkCompile(true, "T8337976.out", "-XDrawDiagnostics", "-XDshould-stop.at=FLOW", "-XDdev", "T8337976.java");
    }
}
