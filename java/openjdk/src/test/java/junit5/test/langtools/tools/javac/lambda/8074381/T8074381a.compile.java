// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/8074381/T8074381a.java
class Compile68e1f978d3d2Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda/8074381");
        fixture("T8074381a.out",
                "T8074381a.java:18:18: compiler.err.prob.found.req: (compiler.misc.no.suitable.functional.intf.inst: T8074381a.Sub)\nT8074381a.java:19:18: compiler.err.prob.found.req: (compiler.misc.no.suitable.functional.intf.inst: T8074381a.Sub)\nT8074381a.java:20:28: compiler.err.does.not.override.abstract: compiler.misc.anonymous.class: T8074381a$1, m(java.lang.Object), T8074381a.Sup\n3 errors\n");
        fixture("T8074381a.java",
                "\n\n\n\n\n\nclass T8074381a {\n    interface Sup<X> {\n        boolean m(X x);\n    }\n\n    interface Sub<X> extends Sup<String> {\n        boolean m(String s);\n    }\n\n    @SuppressWarnings({\"deprecation\", \"removal\"})\n    void testRaw() {\n        Sub s1 = c -> true;\n        Sub s2 = Boolean::new;\n        Sub s3 = new Sub() {\n            @Override\n            public boolean m(String o) { return true; }\n        };\n    }\n\n    @SuppressWarnings({\"deprecation\", \"removal\"})\n    void testNonRaw() {\n        Sub<Integer> s1 = c -> true;\n        Sub<Integer> s2 = Boolean::new;\n        Sub<Integer> s3 = new Sub<Integer>() {\n            @Override\n            public boolean m(String o) { return true; }\n        };\n    }\n}\n");
        checkCompile(true, "T8074381a.out", "-XDrawDiagnostics", "T8074381a.java");
    }
}
