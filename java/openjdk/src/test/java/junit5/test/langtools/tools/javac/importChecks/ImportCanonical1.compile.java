// OpenJDK 25 compiler fixture: test/langtools/tools/javac/importChecks/ImportCanonical1.java
class Compile66da2b2e6dd6Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/importChecks");
        fixture("ImportCanonical1.out",
                "ImportCanonical2.java:4:13: compiler.err.import.requires.canonical: p1.A1.I\n1 error\n");
        fixture("ImportCanonical1.java",
                "\n\n\n\n\n\n\n\n\npackage p1;\nclass A1 { static class I {} }\nclass A2 extends A1 {}\n");
        fixture("ImportCanonical2.java",
                "/* /nodynamiccopyright/ */\n\npackage p1;\nimport p1.A2.I;\n\nclass A3 { I x; }\n");
        checkCompile(true, "ImportCanonical1.out", "-XDrawDiagnostics", "ImportCanonical1.java", "ImportCanonical2.java");
    }
}
