// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/repeatingAnnotations/DefaultTargetTypeUse.java
class Compile75e18e200a41Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations/repeatingAnnotations");
        fixture("DefaultTargetTypeUse.out",
                "DefaultTargetTypeUse.java:16:1: compiler.err.invalid.repeatable.annotation.incompatible.target: Container, DefaultTargetTypeUse\n1 error\n");
        fixture("DefaultTargetTypeUse.java",
                "import java.lang.annotation.*;\n\n\n\n\n\n\n\n@Target({\n    ElementType.TYPE_USE,\n})\n@interface Container {\n  DefaultTargetTypeUse[] value();\n}\n\n@Repeatable(Container.class)\npublic @interface DefaultTargetTypeUse {}\n");
        checkCompile(true, "DefaultTargetTypeUse.out", "-XDrawDiagnostics", "DefaultTargetTypeUse.java");
    }
}
