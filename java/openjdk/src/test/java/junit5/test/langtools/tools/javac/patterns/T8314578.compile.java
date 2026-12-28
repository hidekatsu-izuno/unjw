// OpenJDK 25 compiler fixture: test/langtools/tools/javac/patterns/T8314578.java
class Compile06a9cd077d1cTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/patterns");
        fixture("T8314578.out",
                "T8314578.java:14:18: compiler.err.flows.through.from.pattern\nT8314578.java:15:18: compiler.err.flows.through.to.pattern\nT8314578.java:27:18: compiler.err.flows.through.to.pattern\n3 errors");
        fixture("T8314578.java",
                "\n\n\n\n\n\n\npublic class T8314578 {\n    record R1() {}\n    record R2() {}\n\n    static void test(Object o) {\n        switch (o) {\n            case R1() when o instanceof String s:\n            case R2() when o instanceof Integer i:\n                System.out.println(\"hello: \" + i);\n                break;\n            default:\n                break;\n        }\n    }\n\n    static void test2(Object o) {\n        switch (o) {\n            case R1() when o instanceof String s:\n                System.out.println(\"hello: \" + s);\n            case R2() when o instanceof Integer i:\n                System.out.println(\"hello: \" + i);\n                break;\n            default:\n                break;\n        }\n    }\n\n    static int unnamedInGuardsOK(String s) {\n        return switch (s) {\n            case String _ when s instanceof String _ ->  // should be OK\n                    1;\n            default ->\n                    -1;\n        };\n    }\n}");
        checkCompile(true, "T8314578.out", "-XDrawDiagnostics", "T8314578.java");
    }
}
