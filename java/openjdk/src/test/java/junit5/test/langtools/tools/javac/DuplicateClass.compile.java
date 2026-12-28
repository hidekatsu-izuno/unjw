// OpenJDK 25 compiler fixture: test/langtools/tools/javac/DuplicateClass.java
class Compile0bd3628c7e41Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("DuplicateClass.out",
                "DuplicateClass.java:21:8: compiler.err.duplicate.class: DuplicateClass\n1 error\n");
        fixture("DuplicateClass.java",
                "\n\n\n\n\n\n\n\n\n/**\n * Compiling this translation unit should fail; there is, after all, a\n * duplicate class.  Nonetheless, the compiler should not crash while\n * processing it.\n */\npublic class DuplicateClass {\n    protected Object clone() {\n        super.clone();\n    }\n}\n\npublic class DuplicateClass {}\n");
        checkCompile(true, "DuplicateClass.out", "-XDrawDiagnostics", "DuplicateClass.java");
    }
}
