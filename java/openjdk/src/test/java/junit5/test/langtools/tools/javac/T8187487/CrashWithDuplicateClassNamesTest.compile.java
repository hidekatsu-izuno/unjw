// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T8187487/CrashWithDuplicateClassNamesTest.java
class Compile5c7eb6b45b19Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/T8187487");
        fixture("CrashWithDuplicateClassNamesTest.out",
                "CrashWithDuplicateClassNamesTest.java:12:16: compiler.err.same.binary.name: C1$C2, C2\nCrashWithDuplicateClassNamesTest.java:19:12: compiler.err.same.binary.name: C4, C3$C4\n2 errors\n");
        fixture("CrashWithDuplicateClassNamesTest.java",
                "\n\n\n\n\n\n\nclass CrashWithDuplicateClassNamesTest {\n    static class C1$C2 {}\n\n    static class C1 {\n        static class C2 {}\n    }\n\n    static class C3 {\n        static class C4 {}\n    }\n\n    static class C3$C4 {}\n}\n");
        checkCompile(true, "CrashWithDuplicateClassNamesTest.out", "-XDrawDiagnostics", "CrashWithDuplicateClassNamesTest.java");
    }
}
