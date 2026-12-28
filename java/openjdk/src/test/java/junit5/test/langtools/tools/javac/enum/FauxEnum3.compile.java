// OpenJDK 25 compiler fixture: test/langtools/tools/javac/enum/FauxEnum3.java
class Compilefa90c4ce77eeTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/enum");
        fixture("FauxEnum3.out",
                "FauxEnum3.java:10:14: compiler.err.enum.types.not.extensible\n1 error\n");
        fixture("FauxEnum3.java",
                "\n\n\n\n\n\n\n\n\npublic final class FauxEnum3 extends SpecializedEnum {}\n\nenum SpecializedEnum {\n    RED {\n        boolean special() {return true;}\n    },\n    GREEN,\n    BLUE;\n    boolean special() {return false;}\n}\n");
        checkCompile(true, "FauxEnum3.out", "-XDrawDiagnostics", "FauxEnum3.java");
    }
}
