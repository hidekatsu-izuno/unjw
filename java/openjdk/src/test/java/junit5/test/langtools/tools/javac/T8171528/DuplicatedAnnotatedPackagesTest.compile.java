// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T8171528/DuplicatedAnnotatedPackagesTest.java
class Compile9d32fdd5abb0Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/T8171528");
        fixture("DuplicatedAnnotatedPackagesTest.out",
                "package-info.java:3:9: compiler.warn.pkg-info.already.seen: test\npackage-info.java:2:1: compiler.err.already.annotated: kindname.package, test\n1 error\n1 warning\n");
        fixture("pkg1/package-info.java",
                "/* /nodynamiccopyright/ */\n@Deprecated\npackage test;\n");
        fixture("pkg2/package-info.java",
                "/* /nodynamiccopyright/ */\n@Deprecated\npackage test;\n");
        checkCompile(true, "DuplicatedAnnotatedPackagesTest.out", "-XDrawDiagnostics", "pkg1/package-info.java", "pkg2/package-info.java");
    }
}
