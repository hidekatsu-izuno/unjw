// OpenJDK 25 compiler fixture: test/langtools/tools/javac/VoidArray.java
class Compile5bc6b9e12ca8Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("VoidArray.out",
                "VoidArray.java:12:9: compiler.err.expected: token.identifier\nVoidArray.java:12:13: compiler.err.expected: token.identifier\nVoidArray.java:14:9: compiler.err.expected: token.identifier\nVoidArray.java:14:12: compiler.err.invalid.meth.decl.ret.type.req\nVoidArray.java:14:24: compiler.err.expected: token.identifier\nVoidArray.java:14:28: compiler.err.expected3: ',', ')', '['\n6 errors\n");
        fixture("VoidArray.java",
                "\n\n\n\n\n\n\n\n\npublic\nclass VoidArray {\n    void[] a = null;\n\n    void[] method2(void[][] x) {\n        return null;\n    }\n}\n");
        checkCompile(true, "VoidArray.out", "-XDrawDiagnostics", "VoidArray.java");
    }
}
