// OpenJDK 25 compiler fixture: test/langtools/tools/javac/defaultMethods/private/Private02.java
class Compile901c42132889Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/defaultMethods/private");
        fixture("Private02.out",
                "Private02.java:13:31: compiler.err.illegal.combination.of.modifiers: abstract, private\nPrivate02.java:16:22: compiler.err.already.defined: kindname.method, foo(int), kindname.interface, Private02.I\nPrivate02.java:12:22: compiler.err.missing.meth.body.or.decl.abstract\n3 errors\n");
        fixture("Private02.java",
                "\n\n\n\n\n\n\n\n\npublic class Private02 {\n    interface I {\n        private void foo(String s); // Error: private method must declare body.\n        private abstract void foo(int i, int j); // Error: private & abstract: bad combo\n        void foo(int x); // OK.\n        private I foo() { return null; } // OK.\n        private void foo(int x) {} // Name clash.\n    }\n    interface J extends I {\n        private J foo() { return null; } // OK.\n    }\n    interface K extends J {\n        void foo(); // OK\n    }\n}\n");
        checkCompile(true, "Private02.out", "-XDrawDiagnostics", "Private02.java");
    }
}
