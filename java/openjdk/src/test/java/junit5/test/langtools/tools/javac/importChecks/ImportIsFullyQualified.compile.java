// OpenJDK 25 compiler fixture: test/langtools/tools/javac/importChecks/ImportIsFullyQualified.java
class Compile56a1da149992Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/importChecks");
        fixture("ImportIsFullyQualified.out",
                "ImportIsFullyQualified.java:11:8: compiler.err.doesnt.exist: JobAttributes\n1 error\n");
        fixture("ImportIsFullyQualified.java",
                "\n\n\n\n\n\n\n\n\nimport java.awt.*;\nimport JobAttributes.*;  // class JobAttributes is contained in package java.awt\n\npublic class ImportIsFullyQualified {\n    JobAttributes.DefaultSelectionType x;\n}\n");
        checkCompile(true, "ImportIsFullyQualified.out", "-XDrawDiagnostics", "ImportIsFullyQualified.java");
    }
}
