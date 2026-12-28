// OpenJDK 25 compiler fixture: test/langtools/tools/javac/defaultMethods/private/Private03.java
class Compileb35c9dfea9cbTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/defaultMethods/private");
        fixture("Private03.out",
                "Private03.java:25:22: compiler.err.override.weaker.access: (compiler.misc.clashes.with: goo(int), Private03.K, goo(int), Private03.J), public\nPrivate03.java:24:22: compiler.err.override.weaker.access: (compiler.misc.clashes.with: foo(int), Private03.K, foo(int), Private03.J), public\n2 errors\n");
        fixture("Private03.java",
                "\n\n\n\n\n\n\n\n\npublic class Private03 {\n    interface I {\n        private void foo(int x) {}\n        private void goo(int x) {}\n    }\n\n    interface J extends I {\n        // Verify that we are able to declare a public abstract method with the same signature as a private method in super type.\n        void foo(int x);\n        // Verify that we are able to declare a public default method with the same signature as a private method in super type.\n        default void goo(int x) {}\n    }\n\n    interface K extends J {\n        private void foo(int x) {} // Error, cannot reduce visibility\n        private void goo(int x) {} // Ditto.\n    }\n}\n");
        checkCompile(true, "Private03.out", "-XDrawDiagnostics", "Private03.java");
    }
}
