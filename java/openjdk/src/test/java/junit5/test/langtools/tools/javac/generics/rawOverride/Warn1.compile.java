// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/rawOverride/Warn1.java
class Compilee4554df2d8c5Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/rawOverride");
        fixture("Warn1.java",
                "\n\n\n\n\n\n\n\n\n\n\ninterface Attribute<T> { }\n\ninterface AttributeSet1 {\n    <T> Attribute<T> get(Class<T> category);\n}\n\nclass AttributeSet1Impl implements AttributeSet1 {\n    public Attribute get(Class category) { return null; }\n}\n");
        fixture("Warn1.out",
                "Warn1.java:19:22: compiler.warn.override.unchecked.ret: (compiler.misc.unchecked.implement: get(java.lang.Class), AttributeSet1Impl, <T>get(java.lang.Class<T>), AttributeSet1), Attribute, Attribute<T>\n- compiler.err.warnings.and.werror\n1 error\n1 warning\n");
        checkCompile(false, null, "Warn1.java");
        checkCompile(true, "Warn1.out", "-XDrawDiagnostics", "-Xlint:unchecked", "-Werror", "Warn1.java");
    }
}
