// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/typeAnnotations/failures/target/NotTypeParameter.java
class Compiled2a1b7072576Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/typeAnnotations/failures/target");
        fixture("NotTypeParameter.out",
                "NotTypeParameter.java:13:3: compiler.err.annotation.type.not.applicable\nNotTypeParameter.java:20:3: compiler.err.annotation.type.not.applicable\nNotTypeParameter.java:21:14: compiler.err.annotation.type.not.applicable\n3 errors\n");
        fixture("NotTypeParameter.java",
                "\n\n\n\n\n\n\n\nimport java.lang.annotation.Target;\nimport java.lang.annotation.ElementType;\n\nclass VoidMethod<@A K> {\n  @A void test() { }\n}\n\n@Target(ElementType.TYPE_USE)\n@interface A { }\n\nclass TypeVariable<@B T> {\n  @B T test1() { return null; }\n  void test2(@B T p) {}\n}\n\n@Target(ElementType.TYPE_PARAMETER)\n@interface B { }\n");
        checkCompile(true, "NotTypeParameter.out", "-XDrawDiagnostics", "NotTypeParameter.java");
    }
}
