// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T6379327.java
class Compile5e516f8dccd5Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("T6379327.out",
                "T6379327.java:19:11: compiler.err.except.never.thrown.in.try: java.lang.ClassNotFoundException\n1 error\n");
        fixture("T6379327.java",
                "\n\n\n\n\n\n\n\nimport java.security.*;\npublic class T6379327 {\n    public static void meth(String[] args) {\n        final String name = args[0];\n        try {\n            new PrivilegedExceptionAction() {\n                public Object run() throws ClassNotFoundException {\n                    return Class.forName(name);\n                }\n            };\n        } catch (ClassNotFoundException e) {\n            e.printStackTrace();\n        }\n    }\n}\n");
        checkCompile(true, "T6379327.out", "-XDrawDiagnostics", "T6379327.java");
    }
}
