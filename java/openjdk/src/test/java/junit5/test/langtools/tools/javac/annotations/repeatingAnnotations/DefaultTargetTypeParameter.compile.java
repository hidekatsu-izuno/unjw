// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/repeatingAnnotations/DefaultTargetTypeParameter.java
class Compile82366f08fff6Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/repeatingAnnotations");
        fixture("DefaultTargetTypeParameter.out",
                "DefaultTargetTypeParameter.java:16:1: compiler.err.invalid.repeatable.annotation.incompatible.target: Container, DefaultTargetTypeParameter\n1 error\n");
        fixture("DefaultTargetTypeParameter.java",
                "import java.lang.annotation.*;\n\n\n\n\n\n\n\n@Target({\n    ElementType.TYPE_PARAMETER,\n})\n@interface Container {\n  DefaultTargetTypeParameter[] value();\n}\n\n@Repeatable(Container.class)\npublic @interface DefaultTargetTypeParameter {}\n");
        checkCompile(true, "DefaultTargetTypeParameter.out", "-XDrawDiagnostics", "DefaultTargetTypeParameter.java");
    }
}
