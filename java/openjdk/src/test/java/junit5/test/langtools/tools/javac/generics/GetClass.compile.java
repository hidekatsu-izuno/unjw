// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/GetClass.java
class Compile22d76e097f94Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics");
        fixture("GetClass.out",
                "GetClass.java:12:69: compiler.err.prob.found.req: (compiler.misc.inconvertible.types: java.lang.Class<compiler.misc.type.captureof: 1, ? extends java.lang.Class>, java.lang.Class<? extends java.lang.Class<GetClass>>)\n1 error\n");
        fixture("GetClass.java",
                "\n\n\n\n\n\n\n\n\npublic class GetClass {\n    public static void meth() {\n        Class<? extends Class<GetClass>> x = GetClass.class.getClass();\n    }\n}\n");
        checkCompile(true, "GetClass.out", "-XDrawDiagnostics", "GetClass.java");
    }
}
