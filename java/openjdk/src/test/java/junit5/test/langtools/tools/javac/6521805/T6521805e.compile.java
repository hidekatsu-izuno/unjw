// OpenJDK 25 compiler fixture: test/langtools/tools/javac/6521805/T6521805e.java
class Compile764c02350b6aTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/6521805");
        fixture("T6521805e.out",
                "Sub.java:10:11: compiler.err.cannot.generate.class: p.Inner, (compiler.misc.synthetic.name.conflict: this$0, p.Inner)\n1 error\n");
        fixture("p/Outer.java",
                "/* /nodynamiccopyright/ */\n\npackage p;\n\nimport java.util.Objects;\n\nclass Outer {\n    class Super {\n        {\n            // access enclosing instance so this$0 field is generated\n            Objects.requireNonNull(Outer.this);\n        }\n    }\n}\n");
        fixture("p/Sub.java",
                "/* /nodynamiccopyright/ */\n\npackage p;\n\nclass Inner extends Outer.Super {\n    Inner(Outer t) {\n        t.super();\n    }\n\n    Outer this$0 = null;\n\n    public void foo() {\n        this$0 = new Outer();\n    }\n}\n");
        checkCompile(true, "T6521805e.out", "p/Outer.java", "p/Sub.java", "-XDrawDiagnostics");
        checkCompile(true, "T6521805e.out", "p/Sub.java", "p/Outer.java", "-XDrawDiagnostics");
    }
}
