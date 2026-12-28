// OpenJDK 25 compiler fixture: test/langtools/tools/javac/TryWithResources/ResourceNameConflict.java
class Compiled3cda6e43df4Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/TryWithResources");
        fixture("ResourceNameConflict.out",
                "ResourceNameConflict.java:21:35: compiler.err.already.defined: kindname.variable, tr, kindname.method, test1()\nResourceNameConflict.java:27:39: compiler.err.already.defined: kindname.variable, str, kindname.method, test2(java.lang.String...)\n2 errors\n");
        fixture("ResourceNameConflict.java",
                "\n\n\n\n\n\n\n\n/**\n * Test methods and their description\n * test1() - negative test - local variable used as test resource\n * test2() - negative test - test resource already defined in an enclosing for statement\n */\n\npublic class ResourceNameConflict implements AutoCloseable {\n\n    static final String str = \"asdf\";\n\n    void test1() {\n        String tr = \"A resource spec var cannot have same name as local var.\";\n        try (ResourceNameConflict tr = new ResourceNameConflict()) {\n        }\n    }\n\n    void test2(String... strArray) {\n        for (String str : strArray) {\n            try (ResourceNameConflict str = new ResourceNameConflict()) {\n            }\n        }\n    }\n\n    @Override\n    public void close() {\n    }\n}\n\n");
        checkCompile(true, "ResourceNameConflict.out", "-XDrawDiagnostics", "ResourceNameConflict.java");
    }
}
