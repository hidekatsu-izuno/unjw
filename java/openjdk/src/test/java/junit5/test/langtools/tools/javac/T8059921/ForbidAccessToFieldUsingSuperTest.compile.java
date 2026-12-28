// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T8059921/ForbidAccessToFieldUsingSuperTest.java
class Compilef3372f9c86bfTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/T8059921");
        fixture("ForbidAccessToFieldUsingSuperTest.out",
                "ForbidAccessToFieldUsingSuperTest.java:24:19: compiler.err.not.encl.class: ForbidAccessToFieldUsingSuperTest.T1\nForbidAccessToFieldUsingSuperTest.java:25:19: compiler.err.not.encl.class: ForbidAccessToFieldUsingSuperTest.T1\n2 errors\n");
        fixture("ForbidAccessToFieldUsingSuperTest.java",
                "\n\n\n\n\n\n\npublic class ForbidAccessToFieldUsingSuperTest {\n    class C {\n        int m() { return 0; }\n    }\n\n    interface T {\n        int f = 0;\n        C c = null;\n        default int mm() {\n            return 0;\n        }\n    }\n\n    interface T1 extends T {}\n\n    class X implements T1 {\n        int i = T1.super.f;        //fail\n        int j = T1.super.c.m();    //fail\n\n        void foo(Runnable r) {\n            foo(T1.super::mm);     //should'n fail\n        }\n    }\n}\n");
        checkCompile(true, "ForbidAccessToFieldUsingSuperTest.out", "-XDrawDiagnostics", "ForbidAccessToFieldUsingSuperTest.java");
    }
}
