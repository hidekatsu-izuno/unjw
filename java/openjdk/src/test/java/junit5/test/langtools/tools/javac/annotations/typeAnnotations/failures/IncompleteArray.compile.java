// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/typeAnnotations/failures/IncompleteArray.java
class Compile95dfe95feb6fTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/typeAnnotations/failures");
        fixture("IncompleteArray.out",
                "IncompleteArray.java:11:13: compiler.err.illegal.start.of.type\n1 error\n");
        fixture("IncompleteArray.java",
                "\n\n\n\n\n\n\nimport java.lang.annotation.*;\n\nclass IncompleteArray {\n  int @A [] @A var;\n}\n\n@Target(ElementType.TYPE_USE)\n@interface A { }\n");
        checkCompile(true, "IncompleteArray.out", "-XDrawDiagnostics", "IncompleteArray.java");
    }
}
