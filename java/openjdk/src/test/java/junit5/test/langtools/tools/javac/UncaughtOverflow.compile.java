// OpenJDK 25 compiler fixture: test/langtools/tools/javac/UncaughtOverflow.java
class Compile95922c82f085Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("UncaughtOverflow.out",
                "UncaughtOverflow.java:12:14: compiler.err.int.number.too.large: 100000000000\nUncaughtOverflow.java:13:15: compiler.err.int.number.too.large: -2147483649\n2 errors\n");
        fixture("UncaughtOverflow.java",
                "\n\n\n\n\n\n\n\n\npublic\nclass UncaughtOverflow {\n    int i1 = 100000000000;\n    int i2 = -2147483649;\n}\n");
        checkCompile(true, "UncaughtOverflow.out", "-XDrawDiagnostics", "UncaughtOverflow.java");
    }
}
