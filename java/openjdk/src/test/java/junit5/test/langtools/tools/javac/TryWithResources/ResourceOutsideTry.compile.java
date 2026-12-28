// OpenJDK 25 compiler fixture: test/langtools/tools/javac/TryWithResources/ResourceOutsideTry.java
class Compile17a9545aaf40Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/TryWithResources");
        fixture("ResourceOutsideTry.out",
                "ResourceOutsideTry.java:14:13: compiler.err.cant.resolve.location: kindname.variable, c, , , (compiler.misc.location: kindname.class, ResourceOutsideTry, null)\nResourceOutsideTry.java:16:13: compiler.err.cant.resolve.location: kindname.variable, c, , , (compiler.misc.location: kindname.class, ResourceOutsideTry, null)\n2 errors\n");
        fixture("ResourceOutsideTry.java",
                "\n\n\n\n\n\n\n\nclass ResourceOutsideTry {\n    void test() {\n        try(MyResource c = new MyResource()) {\n        //do something\n        } catch (Exception e) {\n            c.test();\n        } finally {\n            c.test();\n        }\n    }\n    static class MyResource implements AutoCloseable {\n        public void close() throws Exception {}\n        void test() {}\n    }\n}\n");
        checkCompile(true, "ResourceOutsideTry.out", "-XDrawDiagnostics", "ResourceOutsideTry.java");
    }
}
