// OpenJDK 25 compiler fixture: test/langtools/tools/javac/options/release/ReleaseOption.java
class Compile535b9f9befb9Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/options/release");
        fixture("ReleaseOption.java",
                "\n\n\n\n\n\n\n\ninterface ReleaseOption extends java.util.random.RandomGenerator {\n}\n");
        fixture("ReleaseOption.out",
                "ReleaseOption.java:9:49: compiler.err.doesnt.exist: java.util.random\n1 error\n");
        checkCompile(false, null, "ReleaseOption.java");
        checkCompile(true, "ReleaseOption.out", "-XDrawDiagnostics", "--release", "11", "ReleaseOption.java");
    }
}
