// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T5003235/T5003235a.java
class Compile6dcc6265b28eTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/T5003235");
        fixture("T5003235a.out",
                "T5003235a.java:21:10: compiler.err.not.def.access.class.intf.cant.access: defaultM(), Super.Inner\nT5003235a.java:22:10: compiler.err.not.def.access.class.intf.cant.access: protectedM(), Super.Inner\nT5003235a.java:23:10: compiler.err.not.def.access.class.intf.cant.access: publicM(), Super.Inner\nT5003235a.java:24:10: compiler.err.not.def.access.class.intf.cant.access: privateM(), Super.Inner\n4 errors\n");
        fixture("T5003235a.java",
                "\n\n\n\n\n\n\n\nclass Super {\n    Inner i;\n    private class Inner {\n        void defaultM() {}\n        protected void protectedM() {}\n        public void publicM() {}\n        private void privateM() {}\n    }\n}\n\nclass Sub extends Super {\n    void foo() {\n        i.defaultM();\n        i.protectedM();\n        i.publicM();\n        i.privateM();\n    }\n}\n");
        checkCompile(true, "T5003235a.out", "-XDrawDiagnostics", "T5003235a.java");
    }
}
