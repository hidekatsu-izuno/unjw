// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/RefEqual.java
class Compile93959e99b77fTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics");
        fixture("RefEqual.out",
                "RefEqual.java:13:26: compiler.err.incomparable.types: java.lang.Class<java.lang.String>, java.lang.Class<java.lang.Integer>\n1 error\n");
        fixture("RefEqual.java",
                "\n\n\n\n\n\n\n\n\nclass RefEqual {\n    {\n        Class c = null;\n        if (String.class != Integer.class) ;\n    }\n}\n");
        checkCompile(true, "RefEqual.out", "-XDrawDiagnostics", "RefEqual.java");
    }
}
