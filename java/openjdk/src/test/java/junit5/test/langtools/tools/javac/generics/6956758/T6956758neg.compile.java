// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/6956758/T6956758neg.java
class Compile5bb86ccfb403Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/6956758");
        fixture("T6956758neg.out",
                "T6956758neg.java:17:29: compiler.err.report.access: clone(), protected, java.lang.Object\n- compiler.note.unchecked.filename: T6956758neg.java\n- compiler.note.unchecked.recompile\n1 error\n");
        fixture("T6956758neg.java",
                "\n\n\n\n\n\n\n\n\n\nclass T6956758neg {\n\n    interface I {}\n\n    static class C {\n        <T extends Object & I> T cloneObject(T object) throws Exception {\n            return (T)object.clone();\n        }\n    }\n}\n");
        checkCompile(true, "T6956758neg.out", "-XDrawDiagnostics", "T6956758neg.java");
    }
}
