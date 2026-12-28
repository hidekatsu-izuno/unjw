// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/typeAnnotations/failures/target/IncompleteArray.java
class Compile11fc2e2b4c27Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/typeAnnotations/failures/target");
        fixture("IncompleteArray.out",
                "IncompleteArray.java:9:13: compiler.err.illegal.start.of.type\n1 error\n");
        fixture("IncompleteArray.java",
                "\n\n\n\n\n\n\nclass IncompleteArray {\n  int @A [] @A var;\n}\n\n@interface A { }\n");
        checkCompile(true, "IncompleteArray.out", "-XDrawDiagnostics", "IncompleteArray.java");
    }
}
