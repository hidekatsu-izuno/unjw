// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/repeatingAnnotations/WrongVersion.java
class Compiledf06b78eeb30Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/repeatingAnnotations");
        fixture("WrongVersion.java",
                "\n\n\n\n\n\n\nimport java.lang.annotation.Repeatable;\n\n@Ann(1) @Ann(2)\nclass C {\n}\n\n@Repeatable(AnnContainer.class)\n@interface Ann {\n    int value();\n}\n\n@interface AnnContainer {\n    Ann[] value();\n}\n");
        checkCompile(false, null, "WrongVersion.java");
        checkCompile(false, null, "--release", "8", "WrongVersion.java");
    }
}
