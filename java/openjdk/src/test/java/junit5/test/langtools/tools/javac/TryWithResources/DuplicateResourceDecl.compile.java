// OpenJDK 25 compiler fixture: test/langtools/tools/javac/TryWithResources/DuplicateResourceDecl.java
class Compile1a0a1fd53ac0Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/TryWithResources");
        fixture("DuplicateResourceDecl.out",
                "DuplicateResourceDecl.java:12:56: compiler.err.already.defined: kindname.variable, c, kindname.method, meth()\n1 error\n");
        fixture("DuplicateResourceDecl.java",
                "\n\n\n\n\n\n\n\nclass DuplicateResourceDecl {\n\n    public static void meth() {\n        try(MyResource c = new MyResource();MyResource c = new MyResource()) {\n        //do something\n        } catch (Exception e) { }\n    }\n\n    static class MyResource implements AutoCloseable {\n        public void close() throws Exception {}\n    }\n}\n");
        checkCompile(true, "DuplicateResourceDecl.out", "-XDrawDiagnostics", "DuplicateResourceDecl.java");
    }
}
