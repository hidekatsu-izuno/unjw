// OpenJDK 25 compiler fixture: test/langtools/tools/javac/varargs/6993978/T6993978neg.java
class Compile0570c248bee2Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/varargs/6993978");
        fixture("T6993978neg.out",
                "T6993978neg.java:15:9: compiler.warn.unchecked.generic.array.creation: java.util.List<java.lang.String>[]\n- compiler.err.warnings.and.werror\n1 error\n1 warning\n");
        fixture("T6993978neg.java",
                "\n\n\n\n\n\n\n\nimport java.util.List;\n\nclass T6993978neg {\n   @SuppressWarnings({\"varargs\",\"unchecked\"})\n   static <X> void m(X... x) {  }\n   static void test(List<String> ls) {\n       m(ls); //compiler should still give unchecked here\n   }\n}\n");
        checkCompile(true, "T6993978neg.out", "-Xlint:unchecked", "-Werror", "-XDrawDiagnostics", "T6993978neg.java");
    }
}
