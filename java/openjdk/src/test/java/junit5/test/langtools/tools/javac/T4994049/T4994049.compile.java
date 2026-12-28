// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T4994049/T4994049.java
class Compile6a114ccf0677Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/T4994049");
        fixture("T4994049.out",
                "T4994049.java:11:6: compiler.err.expected3: ',', '}', ';'\n1 error\n");
        fixture("T4994049.java",
                "\n\n\n\n\n\n\n\npublic enum T4994049 {\n    FOO {\n    }\n\n    BAR1,\n    BAR2(),\n    BAR3 {},\n    BAR4() {};\n}\n");
        checkCompile(true, "T4994049.out", "-XDrawDiagnostics", "T4994049.java");
    }
}
