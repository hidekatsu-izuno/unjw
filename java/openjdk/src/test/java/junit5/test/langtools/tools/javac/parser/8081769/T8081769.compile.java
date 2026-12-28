// OpenJDK 25 compiler fixture: test/langtools/tools/javac/parser/8081769/T8081769.java
class Compile0ea131ac8d51Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/parser/8081769");
        fixture("T8081769.out",
                "T8081769.java:9:25: compiler.err.expected: token.identifier\nT8081769.java:10:23: compiler.err.expected: token.identifier\nT8081769.java:11:23: compiler.err.expected: token.identifier\nT8081769.java:12:25: compiler.err.expected: token.identifier\nT8081769.java:14:33: compiler.err.expected: token.identifier\n5 errors\n");
        fixture("T8081769.java",
                "\n\n\n\n\n\nclass T8081769 {\n    void test() {\n        Class c1 = this.class;\n        Class c2 = \"\".class;\n        Class c3 = 0 .class;\n        Class c4 = null.class;\n        Object x;\n        Class c5 = x.toString().class;\n    }\n}\n");
        checkCompile(true, "T8081769.out", "-XDrawDiagnostics", "T8081769.java");
    }
}
