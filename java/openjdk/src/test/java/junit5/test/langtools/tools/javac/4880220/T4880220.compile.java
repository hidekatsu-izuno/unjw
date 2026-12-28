// OpenJDK 25 compiler fixture: test/langtools/tools/javac/4880220/T4880220.java
class Compileabac43969618Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/4880220");
        fixture("T4880220.empty.out",
                "");
        fixture("T4880220.java",
                "\n\n\n\n\n\n\n\n\n\n\n\npublic class T4880220 {\n    void m1() {\n        int good_1 = C.m();\n        int good_2 = C.f;\n        int good_3 = C.x;\n\n        C c = new C();\n        int bad_inst_1 = c.m();\n        int bad_inst_2 = c.f;\n        int bad_inst_3 = c.x;\n\n        int bad_expr_1 = c().m();\n        int bad_expr_2 = c().f;\n        int bad_expr_3 = c().x;\n    }\n\n    void m2() {\n        Class<?> good_1 = C.class;\n        Class<?> good_2 = C[].class;\n    }\n\n    void m3() {\n        var obj = new Object() {\n            static void foo() {}\n            static int i = 0;\n        };\n        obj.foo();\n        int j = obj.i;\n    }\n\n    C c() {\n        return new C();\n    }\n\n    static class C {\n        static int m() { return 0; }\n        static int f;\n        static final int x = 3;\n    }\n}\n");
        fixture("T4880220.warn.out",
                "T4880220.java:20:27: compiler.warn.static.not.qualified.by.type: kindname.method, T4880220.C\nT4880220.java:21:27: compiler.warn.static.not.qualified.by.type: kindname.variable, T4880220.C\nT4880220.java:22:27: compiler.warn.static.not.qualified.by.type: kindname.variable, T4880220.C\nT4880220.java:24:29: compiler.warn.static.not.qualified.by.type: kindname.method, T4880220.C\nT4880220.java:25:29: compiler.warn.static.not.qualified.by.type: kindname.variable, T4880220.C\nT4880220.java:26:29: compiler.warn.static.not.qualified.by.type: kindname.variable, T4880220.C\nT4880220.java:39:12: compiler.warn.static.not.qualified.by.type2: kindname.method\nT4880220.java:40:20: compiler.warn.static.not.qualified.by.type2: kindname.variable\n8 warnings\n");
        fixture("T4880220.error.out",
                "T4880220.java:20:27: compiler.warn.static.not.qualified.by.type: kindname.method, T4880220.C\nT4880220.java:21:27: compiler.warn.static.not.qualified.by.type: kindname.variable, T4880220.C\nT4880220.java:22:27: compiler.warn.static.not.qualified.by.type: kindname.variable, T4880220.C\nT4880220.java:24:29: compiler.warn.static.not.qualified.by.type: kindname.method, T4880220.C\nT4880220.java:25:29: compiler.warn.static.not.qualified.by.type: kindname.variable, T4880220.C\nT4880220.java:26:29: compiler.warn.static.not.qualified.by.type: kindname.variable, T4880220.C\nT4880220.java:39:12: compiler.warn.static.not.qualified.by.type2: kindname.method\nT4880220.java:40:20: compiler.warn.static.not.qualified.by.type2: kindname.variable\n- compiler.err.warnings.and.werror\n1 error\n8 warnings\n");
        checkCompile(false, "T4880220.empty.out", "T4880220.java");
        checkCompile(false, "T4880220.warn.out", "-XDrawDiagnostics", "-Xlint:static", "T4880220.java");
        checkCompile(false, "T4880220.warn.out", "-XDrawDiagnostics", "-Xlint:all", "T4880220.java");
        checkCompile(false, "T4880220.empty.out", "-XDrawDiagnostics", "-Xlint:all,-static", "T4880220.java");
        checkCompile(true, "T4880220.error.out", "-XDrawDiagnostics", "-Werror", "-Xlint:all", "T4880220.java");
    }
}
