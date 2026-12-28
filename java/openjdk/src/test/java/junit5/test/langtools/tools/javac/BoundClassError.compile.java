// OpenJDK 25 compiler fixture: test/langtools/tools/javac/BoundClassError.java
class Compile25304fce9d30Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("BoundClassError.out",
                "BoundClassError.java:9:31: compiler.err.cant.inherit.diff.arg: java.lang.Comparable, BoundClassError, java.lang.String\n1 error\n");
        fixture("BoundClassError.java",
                "\n\n\n\n\n\n\n\npublic class BoundClassError <T extends String&Comparable<BoundClassError>> {}\n");
        checkCompile(true, "BoundClassError.out", "-XDrawDiagnostics", "BoundClassError.java");
    }
}
