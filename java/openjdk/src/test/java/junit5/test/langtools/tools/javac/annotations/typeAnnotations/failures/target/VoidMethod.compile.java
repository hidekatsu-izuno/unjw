// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/typeAnnotations/failures/target/VoidMethod.java
class Compiledd8eac56b4caTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/typeAnnotations/failures/target");
        fixture("VoidMethod.out",
                "VoidMethod.java:14:3: compiler.err.annotation.type.not.applicable\nVoidMethod.java:18:3: compiler.err.annotation.type.not.applicable\n2 errors\n");
        fixture("VoidMethod.java",
                "\n\n\n\n\n\n\n\nimport java.lang.annotation.Target;\nimport java.lang.annotation.ElementType;\n\nclass VoidMethod {\n  // Invalid\n  @A void test1() { }\n  // The following is legal:\n  @B void test2() { }\n  // Invalid\n  @C void test3() { }\n  // The following is legal:\n  @D void test4() { }\n}\n\n@Target(ElementType.TYPE_USE)\n@interface A { }\n\n@Target({ElementType.TYPE_USE, ElementType.METHOD})\n@interface B { }\n\n@Target(ElementType.TYPE_PARAMETER)\n@interface C { }\n\n@Target({ElementType.TYPE_PARAMETER, ElementType.METHOD})\n@interface D { }\n");
        checkCompile(true, "VoidMethod.out", "-XDrawDiagnostics", "VoidMethod.java");
    }
}
