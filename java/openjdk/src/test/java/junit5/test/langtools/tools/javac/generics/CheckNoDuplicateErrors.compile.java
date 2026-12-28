// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/CheckNoDuplicateErrors.java
class Compile1b75cf8236d3Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics");
        fixture("CheckNoDuplicateErrors.out",
                "CheckNoDuplicateErrors.java:13:45: compiler.err.cant.inherit.from.final: CheckNoDuplicateErrors_01\nCheckNoDuplicateErrors.java:14:48: compiler.err.intf.expected.here\nCheckNoDuplicateErrors.java:15:39: compiler.err.cant.inherit.from.final: CheckNoDuplicateErrors_01\n3 errors\n");
        fixture("CheckNoDuplicateErrors.java",
                "\n\n\n\n\n\n\n\nimport java.util.ArrayList;\n\nfinal class CheckNoDuplicateErrors_01<T> {}\n\npublic class CheckNoDuplicateErrors extends CheckNoDuplicateErrors_01<String>\n                                    implements ArrayList<String> {\n    CheckNoDuplicateErrors_01 f = new CheckNoDuplicateErrors_01<String> () { };\n}\n");
        checkCompile(true, "CheckNoDuplicateErrors.out", "-XDrawDiagnostics", "CheckNoDuplicateErrors.java");
    }
}
