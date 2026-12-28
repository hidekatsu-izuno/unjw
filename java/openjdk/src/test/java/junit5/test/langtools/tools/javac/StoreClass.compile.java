// OpenJDK 25 compiler fixture: test/langtools/tools/javac/StoreClass.java
class Compile28a0beb6603eTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("StoreClass.out",
                "StoreClass.java:12:19: compiler.err.cant.assign.val.to.var: static final, class\nStoreClass.java:13:12: compiler.err.cant.assign.val.to.var: static final, class\n2 errors\n");
        fixture("StoreClass.java",
                "\n\n\n\n\n\n\n\n\nclass StoreClass {\n    void f() {\n        StoreClass.class = null;\n        int.class = null;\n    }\n}\n");
        checkCompile(true, "StoreClass.out", "-XDrawDiagnostics", "StoreClass.java");
    }
}
