// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/typeAnnotations/failures/IndexArray.java
class Compile8aecf5e5baf5Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/typeAnnotations/failures");
        fixture("IndexArray.out",
                "IndexArray.java:12:15: compiler.err.illegal.start.of.expr\n1 error\n");
        fixture("IndexArray.java",
                "\n\n\n\n\n\n\nimport java.lang.annotation.*;\n\nclass IndexArray {\n  int[] var;\n  int a = var @A [1];\n}\n\n@Target(ElementType.TYPE_USE)\n@interface A { }\n");
        checkCompile(true, "IndexArray.out", "-XDrawDiagnostics", "IndexArray.java");
    }
}
