// OpenJDK 25 compiler fixture: test/langtools/tools/javac/platform/PreviewAPIsWithRelease.java
class Compile7439dba29ab0Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/platform");
        fixture("PreviewAPIsWithRelease.out",
                "PreviewAPIsWithRelease.java:12:11: compiler.err.is.preview: stripIndent()\nPreviewAPIsWithRelease.java:13:22: compiler.warn.is.preview.reflective: RECORD\n1 error\n1 warning\n");
        fixture("PreviewAPIsWithRelease.java",
                "\n\n\n\n\n\n\nimport com.sun.source.tree.Tree.Kind;\n\npublic class PreviewAPIsWithRelease {\n    void test() {\n        \"\".stripIndent();\n        Kind r = Kind.RECORD;\n    }\n}\n");
        checkCompile(true, "PreviewAPIsWithRelease.out", "-XDrawDiagnostics", "--release", "14", "PreviewAPIsWithRelease.java");
    }
}
