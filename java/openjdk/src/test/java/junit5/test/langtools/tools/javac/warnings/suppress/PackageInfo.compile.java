// OpenJDK 25 compiler fixture: test/langtools/tools/javac/warnings/suppress/PackageInfo.java
class Compilec300a70eb0c8Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/warnings/suppress");
        fixture("PackageInfo.out",
                "package-info.java:5:12: compiler.warn.has.been.deprecated: pack.DeprecatedClass, pack\npackage-info.java:2:2: compiler.warn.has.been.deprecated: pack.DeprecatedClass, pack\n2 warnings\n");
        fixture("pack/package-info.java",
                "/* /nodynamiccopyright/ */\n@DeprecatedClass\npackage pack;\n\nimport pack.DeprecatedClass;\n");
        fixture("pack/DeprecatedClass.java",
                "/* /nodynamiccopyright/ */\npackage pack;\n@Deprecated\n@interface DeprecatedClass {\n}\n");
        checkCompile(false, "PackageInfo.out", "--release", "8", "-XDrawDiagnostics", "-Xlint:deprecation,-options", "pack/package-info.java", "pack/DeprecatedClass.java");
    }
}
