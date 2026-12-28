// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/BadReturn.java
class Compilea8798038eaf2Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("BadReturn.out",
                "BadReturn.java:21:42: compiler.err.prob.found.req: (compiler.misc.incompatible.ret.type.in.lambda: (compiler.misc.inconvertible.types: void, java.lang.Comparable<?>))\nBadReturn.java:26:49: compiler.err.prob.found.req: (compiler.misc.incompatible.ret.type.in.lambda: (compiler.misc.inconvertible.types: void, java.lang.Comparable<?>))\n2 errors\n");
        fixture("BadReturn.java",
                "\n\n\n\n\n\n\n\n\nclass BadReturn {\n\n    interface SAM {\n        Comparable<?> m();\n    }\n\n    static void testNeg1() {\n        SAM s = ()-> {\n            if (true) {\n                return \"\";\n            } else {\n                return System.out.println(\"\");\n            }};\n    }\n\n    static void testNeg2() {\n        SAM s = ()-> { return System.out.println(\"\"); };\n    }\n\n    static void testPos() {\n        SAM s = ()-> {\n            if (false) {\n                return 10;\n            }\n            else {\n                return true;\n            }};\n    }\n}\n");
        checkCompile(true, "BadReturn.out", "-XDrawDiagnostics", "BadReturn.java");
    }
}
