// OpenJDK 25 compiler fixture: test/langtools/tools/javac/DefiniteAssignment/DASwitch.java
class Compile52a10b75643fTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/DefiniteAssignment");
        fixture("DASwitch.out",
                "DASwitch.java:22:32: compiler.err.var.might.not.have.been.initialized: b\n1 error\n");
        fixture("DASwitch.java",
                "\n\n\n\n\n\n\n\n\npublic class DASwitch {\n    public static void meth() {\n        int t = 1;\n        {\n            final int x;\n            x = 1;\n        }\n        switch(t) {\n        case 0:\n            Integer b;\n            break;\n        case 1:\n            System.out.println(b.toString());\n        }\n    }\n}\n");
        checkCompile(true, "DASwitch.out", "-XDrawDiagnostics", "DASwitch.java");
    }
}
