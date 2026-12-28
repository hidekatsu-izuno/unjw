// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/neg/Package.java
class Compile81a5d3b1e131Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/neg");
        fixture("Package.out",
                "Package.java:10:1: compiler.err.pkg.annotations.sb.in.package-info.java\n1 error\n");
        fixture("Package.java",
                "\n\n\n\n\n\n\n\n\n@java.lang.annotation.Documented\npackage foo.bar;\n");
        checkCompile(true, "Package.out", "-XDrawDiagnostics", "Package.java");
    }
}
