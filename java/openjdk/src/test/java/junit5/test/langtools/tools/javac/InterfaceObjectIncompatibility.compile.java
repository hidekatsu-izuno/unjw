// OpenJDK 25 compiler fixture: test/langtools/tools/javac/InterfaceObjectIncompatibility.java
class Compile8525313a1379Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("InterfaceObjectIncompatibility.out",
                "InterfaceObjectIncompatibility.java:12:12: compiler.err.override.meth.doesnt.throw: (compiler.misc.cant.override: toString(), InterfaceObjectIncompatibility, toString(), java.lang.Object), java.io.IOException\nInterfaceObjectIncompatibility.java:13:9: compiler.err.override.meth.doesnt.throw: (compiler.misc.cant.override: hashCode(), InterfaceObjectIncompatibility, hashCode(), java.lang.Object), java.lang.Exception\n2 errors\n");
        fixture("InterfaceObjectIncompatibility.java",
                "\n\n\n\n\n\n\n\n\ninterface InterfaceObjectIncompatibility {\n\n    String toString() throws java.io.IOException;\n    int hashCode() throws Exception;\n\n}\n");
        checkCompile(true, "InterfaceObjectIncompatibility.out", "-XDrawDiagnostics", "InterfaceObjectIncompatibility.java");
    }
}
