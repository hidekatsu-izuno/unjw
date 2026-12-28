// OpenJDK 25 compiler fixture: test/langtools/tools/javac/warnings/suppress/ImplicitTest.java
class Compile45f43780e430Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/warnings/suppress");
        fixture("ImplicitTest.out",
                "ImplicitUse.java:4:12: compiler.warn.has.been.deprecated: pack.Dep, pack\n1 warning");
        fixture("pack/ImplicitMain.java",
                "/* /nodynamiccopyright/ */\npackage pack;\n\n@SuppressWarnings(\"deprecation\")\npublic class ImplicitMain {\n    private Object test() {\n        return new ImplicitUse();\n    }\n}\n\n@Deprecated\nclass Dep {\n\n}\n");
        fixture("pack/ImplicitUse.java", "/* /nodynamiccopyright/ */\npackage pack;\n\nimport pack.Dep;\n\npublic class ImplicitUse {\n}\n");
        fixture("pack/package-info.java", "/* /nodynamiccopyright/ */\n@DeprecatedClass\npackage pack;\n\nimport pack.DeprecatedClass;\n");
        checkCompile(false, "ImplicitTest.out", "--release", "8", "-XDrawDiagnostics", "-Xlint:deprecation,-options", "pack/ImplicitMain.java");
    }
}
