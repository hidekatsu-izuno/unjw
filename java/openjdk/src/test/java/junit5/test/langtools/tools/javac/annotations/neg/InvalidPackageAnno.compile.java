// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/neg/InvalidPackageAnno.java
class Compile7c15602acba9Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/neg");
        fixture("InvalidPackageAnno.out",
                "package-info.java:3:1: compiler.err.annotation.type.not.applicable\n1 error\n");
        fixture("bar/package-info.java",
                "/* /nodynamiccopyright/ */\n\n@java.lang.annotation.Documented\npackage bar;\n");
        checkCompile(true, "InvalidPackageAnno.out", "-XDrawDiagnostics", "bar/package-info.java");
    }
}
