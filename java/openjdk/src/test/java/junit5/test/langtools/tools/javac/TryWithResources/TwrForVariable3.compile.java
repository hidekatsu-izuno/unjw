// OpenJDK 25 compiler fixture: test/langtools/tools/javac/TryWithResources/TwrForVariable3.java
class Compile23e771ef269bTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/TryWithResources");
        fixture("TwrForVariable3.out",
                "TwrForVariable3.java:15:14: compiler.err.prob.found.req: (compiler.misc.try.not.applicable.to.type: (compiler.misc.inconvertible.types: java.lang.Object, java.lang.AutoCloseable))\nTwrForVariable3.java:18:14: compiler.err.prob.found.req: (compiler.misc.try.not.applicable.to.type: (compiler.misc.inconvertible.types: java.lang.Object, java.lang.AutoCloseable))\nTwrForVariable3.java:21:18: compiler.err.cant.resolve.location: kindname.class, lang, , , (compiler.misc.location: kindname.package, java, null)\nTwrForVariable3.java:24:14: compiler.err.cant.resolve.location: kindname.variable, java, , , (compiler.misc.location: kindname.class, TwrForVariable3, null)\n4 errors\n");
        fixture("TwrForVariable3.java",
                "\n\n\n\n\npublic class TwrForVariable3 implements AutoCloseable {\n    public static void meth() {\n        TwrForVariable3 v1 = new TwrForVariable3();\n        Object v2 = new Object();\n        Object v3 = new Object() {\n            public void close() {\n            }\n        };\n\n        try (v2) {\n            fail(\"not an AutoCloseable\");\n        }\n        try (v3) {\n            fail(\"not an AutoCloseable although has close() method\");\n        }\n        try (java.lang.Object) {\n            fail(\"not a variable access\");\n        }\n        try (java.lang) {\n            fail(\"not a variable access\");\n        }\n    }\n\n    static void fail(String reason) {\n        throw new RuntimeException(reason);\n    }\n\n    public void close() {\n    }\n\n}\n");
        checkCompile(true, "TwrForVariable3.out", "-XDrawDiagnostics", "-Xlint:-options", "TwrForVariable3.java");
    }
}
