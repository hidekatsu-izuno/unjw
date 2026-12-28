// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/typeAnnotations/failures/target/Constructor.java
class Compileaad4c2be717dTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/typeAnnotations/failures/target");
        fixture("Constructor.out",
                "Constructor.java:17:3: compiler.err.annotation.type.not.applicable\n1 error");
        fixture("Constructor.java",
                "\n\n\n\n\n\n\n\nimport java.lang.annotation.Target;\nimport java.lang.annotation.ElementType;\n\nclass Constructor {\n  // Constructor result type use annotation\n  @A Constructor() { }\n\n  // Not type parameter annotation\n  @B Constructor(int x) { }\n\n  // TODO add err: no \"this\" receiver parameter for constructors\n  // Constructor(@A Constructor this, Object o) { }\n\n  // TODO: support Outer.this.\n}\n\nclass Constructor2 {\n  class Inner {\n    // OK\n    @A Inner() { }\n  }\n}\n\n@Target(ElementType.TYPE_USE)\n@interface A { }\n\n@Target(ElementType.TYPE_PARAMETER)\n@interface B { }\n\n");
        checkCompile(true, "Constructor.out", "-XDrawDiagnostics", "Constructor.java");
    }
}
