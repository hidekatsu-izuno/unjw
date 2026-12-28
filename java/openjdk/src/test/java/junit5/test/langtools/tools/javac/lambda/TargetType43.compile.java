// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/TargetType43.java
class Compile656ce4d6d0bcTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda");
        fixture("TargetType43.out",
                "TargetType43.java:13:20: compiler.err.prob.found.req: (compiler.misc.not.a.functional.intf: java.lang.Object)\nTargetType43.java:13:30: compiler.err.cant.resolve.location: kindname.class, NonExistentClass, , , (compiler.misc.location: kindname.class, TargetType43, null)\nTargetType43.java:14:9: compiler.err.cant.apply.symbol: kindname.method, m, java.lang.Object, @11, kindname.class, TargetType43, (compiler.misc.no.conforming.assignment.exists: (compiler.misc.not.a.functional.intf: java.lang.Object))\nTargetType43.java:14:21: compiler.err.cant.resolve.location: kindname.class, NonExistentClass, , , (compiler.misc.location: kindname.class, TargetType43, null)\n4 errors\n");
        fixture("TargetType43.java",
                "\n\n\n\n\n\n\nclass TargetType43 {\n\n    void m(Object o) { }\n\n    void test(Object obj) {\n        Object o = x-> { new NonExistentClass(x); return 5; };\n        m(x-> { new NonExistentClass(x); return 5; });\n    }\n}\n");
        checkCompile(true, "TargetType43.out", "-XDrawDiagnostics", "TargetType43.java");
    }
}
