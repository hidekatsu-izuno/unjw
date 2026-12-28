// OpenJDK 25 compiler fixture: test/langtools/tools/javac/recovery/NoCrashForError.java
class Compile0008129e1d1bTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/recovery");
        fixture("NoCrashForError.out",
                "NoCrashForError.java:10:13: compiler.err.operator.cant.be.applied: !, java.lang.Number\n1 error\n");
        fixture("NoCrashForError.java",
                "\n\n\n\n\n\npublic class NoCrashForError {\n    private void JDK8286895() {\n        Number n = 17;\n        if (! n instanceof Integer i) {\n            System.out.println(\"not Integer\");\n        }\n    }\n}\n");
        checkCompile(true, "NoCrashForError.out", "-XDshould-stop.at=FLOW", "-XDdev", "-XDrawDiagnostics", "NoCrashForError.java");
    }
}
