// OpenJDK 25 compiler fixture: test/langtools/tools/javac/SuperInit/EarlyAssignmentNoPreview2.java
class Compile60bdd2112bf1Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/SuperInit");
        fixture("EarlyAssignmentNoPreview2.out",
                "EarlyAssignmentNoPreview2.java:12:14: compiler.err.feature.not.supported.in.source: (compiler.misc.feature.flexible.constructors), 24, 25\n1 error\n");
        fixture("EarlyAssignmentNoPreview2.java",
                "\n\n\n\n\n\npublic class EarlyAssignmentNoPreview2 {\n\n    Runnable r;\n\n    public EarlyAssignmentNoPreview2() {\n        this(this.r = () -> System.out.println(\"hello\"));\n    }\n\n    public EarlyAssignmentNoPreview2(Runnable r) {\n    }\n\n    public static void main(String[] args) {\n        new EarlyAssignmentNoPreview2();\n    }\n}\n");
        checkCompile(true, "EarlyAssignmentNoPreview2.out", "--release", "24", "-XDrawDiagnostics", "EarlyAssignmentNoPreview2.java");
    }
}
