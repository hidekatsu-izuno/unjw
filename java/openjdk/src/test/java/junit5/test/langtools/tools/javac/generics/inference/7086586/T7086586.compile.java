// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/inference/7086586/T7086586.java
class Compilef31529feb470Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/inference/7086586");
        fixture("T7086586.out",
                "T7086586.java:14:28: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: compiler.misc.type.captureof: 1, ?, java.lang.String)\nT7086586.java:15:28: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: compiler.misc.type.captureof: 1, ?, java.lang.Number)\nT7086586.java:16:31: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: compiler.misc.type.captureof: 1, ?, java.lang.Exception)\nT7086586.java:17:13: compiler.err.cant.resolve.location.args: kindname.method, nonExistentMethod, , , (compiler.misc.location: kindname.interface, java.util.List<compiler.misc.type.captureof: 1, ?>, null)\n4 errors\n");
        fixture("T7086586.java",
                "\n\n\n\n\n\nimport java.util.List;\n\nclass T7086586 {\n\n    <T> List<T> m(List<? super T> dummy) { return null; }\n\n    void test(List<?> l) {\n        String s = m(l).get(0);\n        Number n = m(l).get(0);\n        Exception e = m(l).get(0);\n        m(l).nonExistentMethod();\n    }\n}\n");
        checkCompile(true, "T7086586.out", "-XDrawDiagnostics", "T7086586.java");
    }
}
