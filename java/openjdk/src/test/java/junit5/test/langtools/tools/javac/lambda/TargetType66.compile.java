// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/TargetType66.java
class Compiled4592fa67a2fTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("TargetType66.out",
                "TargetType66.java:20:9: compiler.err.ref.ambiguous: g, kindname.method, g(TargetType66.SAM1), TargetType66, kindname.method, g(TargetType66.SAM2), TargetType66\nTargetType66.java:21:9: compiler.err.ref.ambiguous: g, kindname.method, g(TargetType66.SAM1), TargetType66, kindname.method, g(TargetType66.SAM2), TargetType66\nTargetType66.java:21:28: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: java.lang.String, java.lang.Integer)\nTargetType66.java:22:9: compiler.err.ref.ambiguous: g, kindname.method, g(TargetType66.SAM1), TargetType66, kindname.method, g(TargetType66.SAM2), TargetType66\nTargetType66.java:23:9: compiler.err.ref.ambiguous: g, kindname.method, g(TargetType66.SAM1), TargetType66, kindname.method, g(TargetType66.SAM2), TargetType66\nTargetType66.java:23:30: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: java.lang.String, java.lang.Character)\nTargetType66.java:24:9: compiler.err.ref.ambiguous: g, kindname.method, g(TargetType66.SAM1), TargetType66, kindname.method, g(TargetType66.SAM2), TargetType66\nTargetType66.java:24:30: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: java.lang.String, java.lang.Character)\n8 errors\n");
        fixture("TargetType66.java",
                "\n\n\n\n\n\nclass TargetType66 {\n    interface SAM1 {\n        void m(String s);\n    }\n\n    interface SAM2 {\n        void m(Integer s);\n    }\n\n    void g(SAM1 s1) { }\n    void g(SAM2 s2) { }\n\n    void test() {\n        g(x->{ String s = x; }); //ambiguous\n        g(x->{ Integer i = x; }); //ambiguous\n        g(x->{ Object o = x; }); //ambiguous\n        g(x->{ Character c = x; }); //error: inapplicable methods\n        g(x->{ Character c = \"\"; }); //error: incompatible types\n    }\n}\n");
        checkCompile(true, "TargetType66.out", "-XDrawDiagnostics", "TargetType66.java");
    }
}
