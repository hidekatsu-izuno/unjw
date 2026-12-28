// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/typeAnnotations/failures/VoidGenericMethod.java
class Compile2853bdc46678Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/typeAnnotations/failures");
        fixture("VoidGenericMethod.out",
                "VoidGenericMethod.java:11:10: compiler.err.annotation.type.not.applicable\n1 error\n");
        fixture("VoidGenericMethod.java",
                "\n\n\n\n\n\n\n\nimport java.lang.annotation.*;\nclass VoidGenericMethod {\n  public @A <T> void method() { }\n}\n\n@Target(ElementType.TYPE_USE)\n@interface A { }\n");
        checkCompile(true, "VoidGenericMethod.out", "-XDrawDiagnostics", "VoidGenericMethod.java");
    }
}
