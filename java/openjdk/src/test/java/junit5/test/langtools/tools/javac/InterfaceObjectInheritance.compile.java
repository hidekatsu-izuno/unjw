// OpenJDK 25 compiler fixture: test/langtools/tools/javac/InterfaceObjectInheritance.java
class Compilec84e1a0ce6d6Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("InterfaceObjectInheritance.out",
                "InterfaceObjectInheritance.java:17:18: compiler.err.cant.resolve.location.args: kindname.method, finalize, , , (compiler.misc.location.1: kindname.variable, i, InterfaceObjectInheritance)\n1 error\n");
        fixture("InterfaceObjectInheritance.java",
                "\n\n\n\n\n\n\n\n\ninterface InterfaceObjectInheritance {\n    class Inner {\n        static void bar(InterfaceObjectInheritance i) {\n            try {\n                // An inner class has access to any protected members, but\n                // according to JLS 9.2, an interface has no protected members,\n                // so this reference to finalize should not compile.\n                i.finalize();\n            } catch (Throwable t) {\n            }\n        }\n    }\n}\n");
        checkCompile(true, "InterfaceObjectInheritance.out", "-XDrawDiagnostics", "InterfaceObjectInheritance.java");
    }
}
