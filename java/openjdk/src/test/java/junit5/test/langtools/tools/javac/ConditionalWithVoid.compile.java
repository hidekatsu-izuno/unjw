// OpenJDK 25 compiler fixture: test/langtools/tools/javac/ConditionalWithVoid.java
class Compilee75ea67fe09aTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("ConditionalWithVoid.out",
                "ConditionalWithVoid.java:12:71: compiler.err.void.not.allowed.here\nConditionalWithVoid.java:14:53: compiler.err.void.not.allowed.here\nConditionalWithVoid.java:16:82: compiler.err.void.not.allowed.here\nConditionalWithVoid.java:18:64: compiler.err.void.not.allowed.here\n4 errors\n");
        fixture("ConditionalWithVoid.java",
                "\n\n\n\n\n\n\n\npublic class ConditionalWithVoid {\n    public void test(Object o, String s) {\n        // Should fail to compile since Object.wait() has a void return type. Poly case.\n        System.out.println(o instanceof String ? o.hashCode() : o.wait());\n        // Should fail to compile since Object.wait() has a void return type. Standalone case.\n        (o instanceof String ? o.hashCode() : o.wait()).toString();\n        // Should fail to compile since Object.wait() has a void return type. Poly case.\n        System.out.println(switch (s) {case \"\" -> o.hashCode(); default -> o.wait();});\n        // Should fail to compile since Object.wait() has a void return type. Standalone case.\n        (switch (s) {case \"\" -> o.hashCode(); default -> o.wait();}).toString();\n    }\n}\n");
        checkCompile(true, "ConditionalWithVoid.out", "-XDrawDiagnostics", "ConditionalWithVoid.java");
    }
}
