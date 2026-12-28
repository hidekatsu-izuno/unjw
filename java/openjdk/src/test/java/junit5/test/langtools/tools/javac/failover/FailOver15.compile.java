// OpenJDK 25 compiler fixture: test/langtools/tools/javac/failover/FailOver15.java
class Compile50a8cd2a4fa4Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/failover");
        fixture("FailOver15.out",
                "FailOver15.java:17:10: compiler.err.expected: ';'\nFailOver15.java:11:13: compiler.err.cant.resolve.location: kindname.class, UnknownClass, , , (compiler.misc.location: kindname.class, Test, null)\n2 errors\n");
        fixture("FailOver15.java",
                "\n\n\n\n\n\n\n\nclass Test {\n    void m() {\n        new UnknownClass<String, Void>() {\n            public String getString() {\n                String s = \"\";\n                s += \"more\";\n                return s;\n            }\n        }\n    }\n}\n");
        checkCompile(true, "FailOver15.out", "-XDrawDiagnostics", "--should-stop=at=FLOW", "-XDdev", "FailOver15.java");
    }
}
