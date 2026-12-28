// OpenJDK 25 compiler fixture: test/langtools/tools/javac/T8029102/WarnSerializableLambdaTestb.java
class Compile8e884d58d708Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/T8029102");
        fixture("WarnSerializableLambdaTestb.out",
                "WarnSerializableLambdaTestb.java:36:40: compiler.warn.access.to.member.from.serializable.element: j\nWarnSerializableLambdaTestb.java:50:25: compiler.warn.access.to.member.from.serializable.element: r\n- compiler.err.warnings.and.werror\n1 error\n2 warnings\n");
        fixture("WarnSerializableLambdaTestb.java",
                "\n\n\n\n\n\n\n\n\nimport java.io.Serializable;\n\npublic class WarnSerializableLambdaTestb {\n     public void foo(Secret1 secret) {\n         Object o = (Runnable & java.io.Serializable) () -> { secret.test(); };\n     }\n\n     public void bar(Secret2 secret) {\n         Object o = (Runnable & java.io.Serializable) () -> { secret.test(); };\n     }\n\n     private class Secret1 {\n         public void test() {}\n     }\n\n     static private class Secret2 {\n         public void test() {}\n     }\n\n     class TestInner {\n        private int j = 0;\n        void m() {\n            Serializable s = new Serializable() {\n                int i;\n                void m() {\n                    i = 0;  // don't warn\n                    System.out.println(j); //warn\n                }\n            };\n        }\n    }\n\n    class TestInner2 {\n        class W implements Serializable {\n            public int p = 0;\n            class I {\n                public int r = 0;\n                class K implements Serializable {\n                    void m() {\n                        p = 1;  // don't warn owner is serializable\n                        r = 2;  // warn owner is not serializable\n                    }\n                }\n            }\n        }\n    }\n}\n");
        checkCompile(true, "WarnSerializableLambdaTestb.out", "-XDrawDiagnostics", "-Werror", "-XDwarnOnAccessToMembers", "WarnSerializableLambdaTestb.java");
    }
}
