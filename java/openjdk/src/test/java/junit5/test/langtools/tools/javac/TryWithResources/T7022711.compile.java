// OpenJDK 25 compiler fixture: test/langtools/tools/javac/TryWithResources/T7022711.java
class Compilea4f246646d3eTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/TryWithResources");
        fixture("T7022711.out",
                "T7022711.java:15:19: compiler.err.cant.resolve.location.args: kindname.method, getChar, , , (compiler.misc.location.1: kindname.variable, is, java.io.DataInputStream)\nT7022711.java:24:19: compiler.err.cant.resolve.location.args: kindname.method, getChar, , , (compiler.misc.location.1: kindname.variable, is, java.io.DataInputStream)\n2 errors\n");
        fixture("T7022711.java",
                "\n\n\n\n\n\n\nimport java.io.*;\n\nclass T7022711 {\n    public static void meth() {\n        // declared resource\n        try (DataInputStream is = new DataInputStream(new FileInputStream(\"x\"))) {\n            while (true) {\n                is.getChar();  // method not found\n            }\n        } catch (EOFException e) {\n        }\n\n        // resource as variable\n        DataInputStream is = new DataInputStream(new FileInputStream(\"x\"));\n        try (is) {\n            while (true) {\n                is.getChar();  // method not found\n            }\n        } catch (EOFException e) {\n        }\n    }\n}\n\n");
        checkCompile(true, "T7022711.out", "-XDrawDiagnostics", "T7022711.java");
    }
}
