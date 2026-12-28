// OpenJDK 25 compiler fixture: test/langtools/tools/javac/patterns/EnsureTypesOrderTest.java
class Compilea616da11f385Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/patterns");
        fixture("EnsureTypesOrderTest.out",
                "EnsureTypesOrderTest.java:9:13: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: java.lang.String[], java.lang.String)\n1 error");
        fixture("EnsureTypesOrderTest.java",
                "\n\n\n\n\n\npublic class EnsureTypesOrderTest {\n    public static void meth(String[] args) {\n        if (args instanceof String s) {\n            System.out.println(\"Broken\");\n        }\n    }\n}\n");
        checkCompile(true, "EnsureTypesOrderTest.out", "-XDrawDiagnostics", "EnsureTypesOrderTest.java");
    }
}
