// OpenJDK 25 compiler fixture: test/langtools/tools/javac/TryWithResources/BadTwr.java
class Compile4085f576b5c1Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/TryWithResources");
        fixture("BadTwr.out",
                "BadTwr.java:12:46: compiler.err.already.defined: kindname.variable, r1, kindname.method, meth(java.lang.String...)\nBadTwr.java:17:20: compiler.err.already.defined: kindname.variable, args, kindname.method, meth(java.lang.String...)\nBadTwr.java:20:13: compiler.err.cant.assign.val.to.var: final, thatsIt\nBadTwr.java:25:24: compiler.err.already.defined: kindname.variable, name, kindname.method, meth(java.lang.String...)\n4 errors\n");
        fixture("BadTwr.java",
                "\n\n\n\n\n\n\n\npublic class BadTwr implements AutoCloseable {\n    public static void meth(String... args) {\n        // illegal repeated name\n        try(BadTwr r1 = new BadTwr(); BadTwr r1 = new BadTwr()) {\n            System.out.println(r1.toString());\n        }\n\n        // illegal duplicate name of method argument\n        try(BadTwr args = new BadTwr()) {\n            System.out.println(args.toString());\n            final BadTwr thatsIt = new BadTwr();\n            thatsIt = null;\n        }\n\n        try(BadTwr name = new BadTwr()) {\n            // illegal duplicate name of enclosing try\n            try(BadTwr name = new BadTwr()) {\n                System.out.println(name.toString());\n            }\n        }\n\n    }\n\n    public void close() {\n        ;\n    }\n}\n");
        checkCompile(true, "BadTwr.out", "-XDrawDiagnostics", "BadTwr.java");
    }
}
