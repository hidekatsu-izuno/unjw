// OpenJDK 25 compiler fixture: test/langtools/tools/javac/6304921/T6304921.java
class Compile3ed81bdbdb3bTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/6304921");
        fixture("T6304921.out",
                "T6304921.java:29:34: compiler.warn.raw.class.use: java.util.ArrayList, java.util.ArrayList<E>\nT6304921.java:29:30: compiler.warn.prob.found.req: (compiler.misc.unchecked.assign), java.util.ArrayList, java.util.List<java.lang.Integer>\n- compiler.err.warnings.and.werror\nT6304921.java:35:15: compiler.err.cant.resolve.location: kindname.variable, orr, , , (compiler.misc.location: kindname.class, java.lang.System, null)\nT6304921.java:38:20: compiler.err.operator.cant.be.applied.1: +, int, boolean\n3 errors\n2 warnings\n");
        fixture("T6304921.java",
                "\n\n\n\n\n\nimport java.util.ArrayList;\nimport java.util.List;\n\nclass T6304921 {\n    void m1(int i) {\n        switch (i) {\n        case 1:\n            i++;\n            // fallthrough\n        default:\n        }\n\n        try {\n            i++;\n        }\n        finally {\n            throw new Error();\n            // finally does not complete normally\n        }\n    }\n\n    void m2() {\n        List<Integer> list = new ArrayList();\n    }\n}\n\nclass X {\n    void m1() {\n        System.orr.println(\"abc\"); // name not found\n    }\n    boolean m2() {\n        return 123 + true; // bad binary expression\n    }\n}\n");
        checkCompile(true, "T6304921.out", "-XDcompilePolicy=bytodo", "-XDrawDiagnostics", "-Xjcov", "-Xlint:all", "-Werror", "T6304921.java");
    }
}
