// OpenJDK 25 compiler fixture: test/langtools/tools/javac/cast/6302956/T6302956.java
class Compilecb77ee9f7fbdTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/cast/6302956");
        fixture("T6302956.out",
                "T6302956.java:12:57: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: java.util.Properties, java.util.Map<java.lang.String,java.lang.String>)\n1 error\n");
        fixture("T6302956.java",
                "\n\n\n\n\n\n\nimport java.util.Map;\n\npublic class T6302956 {\n    Object test() {\n        return (Map<String, String>)System.getProperties();\n    }\n}\n");
        checkCompile(true, "T6302956.out", "-XDrawDiagnostics", "T6302956.java");
    }
}
