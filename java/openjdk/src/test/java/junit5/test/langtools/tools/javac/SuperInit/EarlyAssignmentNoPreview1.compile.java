// OpenJDK 25 compiler fixture: test/langtools/tools/javac/SuperInit/EarlyAssignmentNoPreview1.java
class Compileae87a2cf2121Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/SuperInit");
        fixture("EarlyAssignmentNoPreview1.out",
                "EarlyAssignmentNoPreview1.java:12:14: compiler.err.feature.not.supported.in.source: (compiler.misc.feature.flexible.constructors), 24, 25\n1 error\n");
        fixture("EarlyAssignmentNoPreview1.java",
                "\n\n\n\n\n\npublic class EarlyAssignmentNoPreview1 {\n\n    Runnable r;\n\n    public EarlyAssignmentNoPreview1() {\n        this(r = () -> System.out.println(\"hello\"));\n    }\n\n    public EarlyAssignmentNoPreview1(Runnable r) {\n    }\n\n    public static void main(String[] args) {\n        new EarlyAssignmentNoPreview1();\n    }\n}\n");
        checkCompile(true, "EarlyAssignmentNoPreview1.out", "--release", "24", "-XDrawDiagnostics", "EarlyAssignmentNoPreview1.java");
    }
}
