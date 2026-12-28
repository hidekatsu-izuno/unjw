// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/typeAnnotations/failures/target/NotTypeUse.java
class Compile54f3f1fe30efTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/typeAnnotations/failures/target");
        fixture("NotTypeUse.out",
                "NotTypeUse.java:13:3: compiler.err.annotation.type.not.applicable\n1 error\n");
        fixture("NotTypeUse.java",
                "\n\n\n\n\n\n\n\nimport java.lang.annotation.Target;\nimport java.lang.annotation.ElementType;\n\nclass VoidMethod {\n  @A void test() { }\n}\n\n@Target(ElementType.TYPE)\n@interface A { }\n");
        checkCompile(true, "NotTypeUse.out", "-XDrawDiagnostics", "NotTypeUse.java");
    }
}
