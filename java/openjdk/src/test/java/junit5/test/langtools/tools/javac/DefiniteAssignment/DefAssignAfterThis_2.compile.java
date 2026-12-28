// OpenJDK 25 compiler fixture: test/langtools/tools/javac/DefiniteAssignment/DefAssignAfterThis_2.java
class Compilee4775c99f783Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/DefiniteAssignment");
        fixture("DefAssignAfterThis_2.java",
                "\n\n\n\n\n\n\n\n\n/*\n * This program should compile without errors.\n */\n\npublic class DefAssignAfterThis_2 {\n\n    final int x;\n\n    DefAssignAfterThis_2() {\n        this(0);\n        // 'x' should be definitely assigned here\n    }\n\n    DefAssignAfterThis_2(int i) {\n        x = 1;\n    }\n}\n");
        checkCompile(false, null, "DefAssignAfterThis_2.java");
    }
}
