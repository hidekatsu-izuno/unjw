// OpenJDK 25 compiler fixture: test/langtools/tools/javac/defaultMethods/private/Private06.java
class Compile9f78ff47fcf6Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/defaultMethods/private");
        fixture("Private06.out",
                "Private06.java:9:5: compiler.err.bad.functional.intf.anno.1: (compiler.misc.not.a.functional.intf.1: Private06.NAFI, (compiler.misc.no.abstracts: kindname.interface, Private06.NAFI))\nPrivate06.java:21:31: compiler.err.prob.found.req: (compiler.misc.not.a.functional.intf.1: Private06.NAFI, (compiler.misc.no.abstracts: kindname.interface, Private06.NAFI))\nPrivate06.java:28:27: compiler.err.prob.found.req: (compiler.misc.invalid.mref: kindname.method, (compiler.misc.report.access: foo(), private, Private06.NAFI))\n3 errors\n");
        fixture("Private06.java",
                "\n\n\n\n\n\n\npublic class Private06 {\n    @FunctionalInterface\n    interface NAFI {\n        private void foo() {\n        }\n    }\n\n    @FunctionalInterface\n    interface FI {\n        void foo(NAFI nafi);\n    }\n\n    public static void meth() {\n        Private06.NAFI nafi = () -> {};\n        Private06.FI fi = Private06.NAFI::foo; // OK.\n    }\n}\n\nclass Private06_01 {\n    public static void meth() {\n        Private06.FI fi = Private06.NAFI::foo; // NOT OK.\n    }\n}\n");
        checkCompile(true, "Private06.out", "-XDrawDiagnostics", "Private06.java");
    }
}
