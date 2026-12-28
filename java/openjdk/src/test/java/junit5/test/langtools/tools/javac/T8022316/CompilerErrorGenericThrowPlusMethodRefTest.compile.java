// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T8022316/CompilerErrorGenericThrowPlusMethodRefTest.java
class Compile96d0ded80221Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/T8022316");
        fixture("CompilerErrorGenericThrowPlusMethodRefTest.out",
                "CompilerErrorGenericThrowPlusMethodRefTest.java:30:26: compiler.err.unreported.exception.need.to.catch.or.throw: java.lang.Exception\n1 error\n");
        fixture("CompilerErrorGenericThrowPlusMethodRefTest.java",
                "\n\n\n\n\n\n\n@SuppressWarnings(\"unchecked\")\npublic class CompilerErrorGenericThrowPlusMethodRefTest {\n    interface SAM11 {\n        public <E extends Throwable> void foo() throws E ;\n    }\n\n    interface SAM12 extends SAM11{\n        @Override\n        public void foo() throws Throwable;\n    }\n\n    public void boo() throws RuntimeException {}\n\n    static void test1() {\n        try {\n            SAM12 s2 = new CompilerErrorGenericThrowPlusMethodRefTest()::boo;\n            s2.foo();\n        } catch(Throwable ex) {}\n    }\n\n    static void test2() {\n        SAM11 s1 = null;\n        s1.<Exception>foo();\n        s1.<RuntimeException>foo();\n    }\n\n    interface SAM21 {\n        <E extends Exception> void m(E arg) throws E;\n    }\n\n    interface SAM22 {\n        <F extends Exception> void m(F arg) throws F;\n    }\n\n    interface SAM23 extends SAM21, SAM22 {}\n\n    public <E extends Exception> void bar(E e) throws E {}\n\n    static <E extends Exception> void test3(E e) {\n        try {\n            SAM23 s2 = new CompilerErrorGenericThrowPlusMethodRefTest()::bar;\n            s2.m(e);\n        } catch(Exception ex) {}\n    }\n\n}\n");
        checkCompile(true, "CompilerErrorGenericThrowPlusMethodRefTest.out", "-XDrawDiagnostics", "CompilerErrorGenericThrowPlusMethodRefTest.java");
    }
}
