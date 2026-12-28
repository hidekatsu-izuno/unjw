// OpenJDK 25 compiler fixture: test/langtools/tools/javac/LocalClasses_2.java
class Compile2d3a657ec957Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac");
        fixture("LocalClasses_2.out",
                "LocalClasses_2.java:15:13: compiler.err.already.defined: kindname.class, Local, kindname.method, foo()\n1 error\n");
        fixture("LocalClasses_2.java",
                "\n\n\n\n\n\n\n\n\nclass LocalClasses_2 {\n\n    void foo() {\n        class Local { }\n        {\n            class Local { }                     // ERROR\n        }\n    }\n\n    void bar() {\n\n        class Local { }\n\n        class Baz {\n            void quux() {\n                class Local { }                 // OK\n            }\n        }\n\n        class Quux {\n            void baz() {\n                class Random {\n                    void quem() {\n                        class Local { }         // OK\n                    }\n                }\n            }\n        }\n    }\n}\n");
        checkCompile(true, "LocalClasses_2.out", "-XDrawDiagnostics", "LocalClasses_2.java");
    }
}
