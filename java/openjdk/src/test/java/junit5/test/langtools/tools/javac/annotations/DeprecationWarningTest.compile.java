// OpenJDK 25 compiler fixture: test/langtools/tools/javac/annotations/DeprecationWarningTest.java
class Compile5b946b405f65Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/annotations");
        fixture("DeprecationWarningTest.out",
                "DeprecationWarningTest.java:14:7: compiler.warn.has.been.deprecated: b(), Anno\n- compiler.err.warnings.and.werror\n1 error\n1 warning\n");
        fixture("DeprecationWarningTest.java",
                "\n\n\n\n\n\n\n// both classes can't be inside the same outermost class or the compiler wont emit the warning as `9.6.4.6 @Deprecated` mandates\n@interface Anno {\n    @Deprecated\n    boolean b() default false;\n}\n\n@Anno(b = true)\nclass Foo {}\n");
        checkCompile(true, "DeprecationWarningTest.out", "-deprecation", "-Werror", "-XDrawDiagnostics", "DeprecationWarningTest.java");
    }
}
