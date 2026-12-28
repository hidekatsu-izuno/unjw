// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T5024091/T5024091.java
class Compilec3ee8a3c1e89Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/T5024091");
        fixture("T5024091.out",
                "T5024091.java:12:29: compiler.err.cant.access: java.lang.StringBuilder, (compiler.misc.user.selected.completion.failure)\n1 error\n");
        fixture("T5024091.java",
                "\n\n\n\n\n\n\n\npublic class T5024091 {\n    private final String[] stringArray = {\"s\", \"t\", \"r\"};\n    public void foo() {\n        String str = \"S = \" + stringArray[0];\n    }\n}\n");
        checkCompile(true, "T5024091.out", "-XDfailcomplete=java.lang.StringBuilder", "-XDdev", "-XDrawDiagnostics", "-XDstringConcat=inline", "T5024091.java");
    }
}
