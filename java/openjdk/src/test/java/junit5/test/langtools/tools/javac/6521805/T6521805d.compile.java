// OpenJDK 25 compiler fixture: test/langtools/tools/javac/6521805/T6521805d.java
class Compile7b3e72c135b6Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/6521805");
        fixture("T6521805d.out",
                "T6521805d.java:20:18: compiler.err.cannot.generate.class: T6521805.Inner, (compiler.misc.synthetic.name.conflict: this$0, T6521805.Inner)\n1 error\n");
        fixture("T6521805d.java",
                "\n\n\n\n\n\n\n\n\nimport java.util.Objects;\n\nclass T6521805 {\n\n    static class Inner extends T6521805.Outer {\n\n        Inner(T6521805 t) {\n            t.super();\n        }\n\n        T6521805 this$0 = null;\n\n        public void foo() {\n            this$0 = new T6521805();\n        }\n    }\n\n    class Outer {\n        {\n            // access enclosing instance so this$0 field is generated\n            Objects.requireNonNull(T6521805.this);\n        }\n    }\n\n}\n");
        checkCompile(true, "T6521805d.out", "T6521805d.java", "-XDrawDiagnostics");
    }
}
