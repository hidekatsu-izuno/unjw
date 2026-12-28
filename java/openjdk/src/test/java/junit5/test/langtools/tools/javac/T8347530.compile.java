// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T8347530.java
class Compile1301b5630e25Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("T8347530.out",
                "T8347530.java:10:33: compiler.err.invalid.permits.clause: (compiler.misc.doesnt.implement.sealed: kindname.class, T8347530.B0)\nT8347530.java:13:33: compiler.err.invalid.permits.clause: (compiler.misc.doesnt.implement.sealed: kindname.record, T8347530.B1)\nT8347530.java:16:33: compiler.err.invalid.permits.clause: (compiler.misc.doesnt.implement.sealed: kindname.enum, T8347530.B2)\nT8347530.java:19:33: compiler.err.invalid.permits.clause: (compiler.misc.doesnt.implement.sealed: kindname.interface, T8347530.B3)\nT8347530.java:23:29: compiler.err.invalid.permits.clause: (compiler.misc.doesnt.extend.sealed: T8347530.S0)\n5 errors\n");
        fixture("T8347530.java",
                "\n\n\n\n\n\n\nclass T8347530 {\n    // sealed interfaces\n    sealed interface A0 permits B0 {}\n    class B0 {}     // class {0} must implement sealed interface\n\n    sealed interface A1 permits B1 {}\n    record B1() {}  // record {0} must implement sealed interface\n\n    sealed interface A2 permits B2 {}\n    enum B2 {}      // enum {0} must implement sealed interface\n\n    sealed interface A3 permits B3 {}\n    interface B3 {} // interface {0} must implement sealed interface\n\n    // sealed classes\n    sealed class C0 permits S0 {}\n    class S0 {}     // class {0} must extend sealed class\n\n    // record cannot extend other classes in general\n    // enums cannot extend other classes in general\n    // interfaces cannot extend other classes in general\n}\n");
        checkCompile(true, "T8347530.out", "-XDrawDiagnostics", "T8347530.java");
    }
}
