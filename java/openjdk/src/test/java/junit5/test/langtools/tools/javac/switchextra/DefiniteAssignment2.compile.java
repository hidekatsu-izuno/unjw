// OpenJDK 25 compiler fixture: test/langtools/tools/javac/switchextra/DefiniteAssignment2.java
class Compile9483f14d6c24Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/switchextra");
        fixture("DefiniteAssignment2.out",
                "DefiniteAssignment2.java:20:28: compiler.err.var.might.not.have.been.initialized: x\nDefiniteAssignment2.java:31:28: compiler.err.var.might.not.have.been.initialized: x\nDefiniteAssignment2.java:42:28: compiler.err.var.might.not.have.been.initialized: x\nDefiniteAssignment2.java:52:28: compiler.err.var.might.not.have.been.initialized: x\nDefiniteAssignment2.java:62:28: compiler.err.var.might.not.have.been.initialized: x\nDefiniteAssignment2.java:73:28: compiler.err.var.might.not.have.been.initialized: x\n6 errors\n");
        fixture("DefiniteAssignment2.java",
                "\n\n\n\n\npublic class DefiniteAssignment2 {\n\n    public static void meth() {\n        int a = 0;\n        E e = E.A;\n\n        {\n        int x;\n\n        switch(a) {\n            case 0: break;\n            default: x = 1; break;\n        }\n\n        System.err.println(x);\n        }\n\n        {\n        int x;\n\n        switch(a) {\n            case 0 -> {}\n            default -> x = 1;\n        }\n\n        System.err.println(x);\n        }\n\n        {\n        int x;\n\n        switch(a) {\n            case 0: x = 0; break;\n            default:\n        }\n\n        System.err.println(x);\n        }\n\n        {\n        int x;\n\n        switch(e) {\n            case A, B, C -> x = 0;\n        }\n\n        System.err.println(x);\n        }\n\n        {\n        int x;\n\n        switch(e) {\n            case A, B, C -> { x = 0; }\n        }\n\n        System.err.println(x);\n        }\n\n        {\n        int x;\n\n        switch(e) {\n            case A, B -> { x = 0; }\n            case C -> throw new IllegalStateException();\n        }\n\n        System.err.println(x);\n        }\n    }\n\n    enum E {\n        A, B, C;\n    }\n}\n");
        checkCompile(true, "DefiniteAssignment2.out", "-XDrawDiagnostics", "DefiniteAssignment2.java");
    }
}
