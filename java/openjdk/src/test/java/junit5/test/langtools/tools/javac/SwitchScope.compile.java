// OpenJDK 25 compiler fixture: test/langtools/tools/javac/SwitchScope.java
class Compilecc1825dd9a72Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("SwitchScope.out",
                "SwitchScope.java:22:28: compiler.err.cant.resolve.location: kindname.class, Local, , , (compiler.misc.location: kindname.class, SwitchScope, null)\n1 error\n");
        fixture("SwitchScope.java",
                "\n\n\n\n\n\n\n\n\npublic class SwitchScope {\n    public static void meth(String[] args) {\n        switch (args.length) {\n        case 0:\n            final int k;\n            k = 12;\n            class Local {\n                int j = k;\n            }\n        case 1:\n            // the scope of a local class does not extend from one\n            // switch case to the next.\n            Object o = new Local();\n        }\n    }\n}\n");
        checkCompile(true, "SwitchScope.out", "-XDrawDiagnostics", "SwitchScope.java");
    }
}
