// OpenJDK 25 compiler fixture: test/langtools/tools/javac/SuperInit/EarlyAssignmentNoPreview3.java
class Compile5fe6c355c006Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/SuperInit");
        fixture("EarlyAssignmentNoPreview3.out",
                "EarlyAssignmentNoPreview3.java:12:39: compiler.err.feature.not.supported.in.source: (compiler.misc.feature.flexible.constructors), 24, 25\n1 error\n");
        fixture("EarlyAssignmentNoPreview3.java",
                "\n\n\n\n\n\npublic class EarlyAssignmentNoPreview3 {\n\n    Runnable r;\n\n    public EarlyAssignmentNoPreview3() {\n        this(EarlyAssignmentNoPreview3.this.r = () -> System.out.println(\"hello\"));\n    }\n\n    public EarlyAssignmentNoPreview3(Runnable r) {\n    }\n\n    public static void main(String[] args) {\n        new EarlyAssignmentNoPreview3();\n    }\n}\n");
        checkCompile(true, "EarlyAssignmentNoPreview3.out", "--release", "24", "-XDrawDiagnostics", "EarlyAssignmentNoPreview3.java");
    }
}
