// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T6794959.java
class Compile88faac341f41Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("T6794959.java",
                "\n\n\n\n\n\n\n\n\n\nclass T6794959 {\n    String s;\n}\n");
        fixture("T6794959a.out",
                "T6794959.java:12:5: compiler.err.cant.resolve.location: kindname.class, String, , , (compiler.misc.location: kindname.class, T6794959, null)\n1 error\n");
        fixture("T6794959b.out",
                "expected diagnostic keys not found: [compiler.err.cant.resolve.location]\n");
        checkCompile(false, null, "T6794959.java");
        checkCompile(true, "T6794959a.out", "-XDrawDiagnostics", "-XDfailcomplete=java.lang.String", "T6794959.java");
        checkCompile(false, null, "-XDfailcomplete=java.lang.String", "-XDexpectKeys=compiler.err.cant.resolve.location", "T6794959.java");
        checkCompile(true, "T6794959b.out", "-XDrawDiagnostics", "-XDexpectKeys=compiler.err.cant.resolve.location", "T6794959.java");
    }
}
