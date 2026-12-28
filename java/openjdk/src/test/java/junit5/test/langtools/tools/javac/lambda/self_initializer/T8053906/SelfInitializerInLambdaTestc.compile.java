// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/self_initializer/T8053906/SelfInitializerInLambdaTestc.java
class Compile96690aa410d2Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda/self_initializer/T8053906");
        fixture("SelfInitializerInLambdaTestc.out",
                "SelfInitializerInLambdaTestc.java:14:36: compiler.err.illegal.self.ref\nSelfInitializerInLambdaTestc.java:21:49: compiler.err.illegal.self.ref\n2 errors\n");
        fixture("SelfInitializerInLambdaTestc.java",
                "\n\n\n\n\n\n\npublic class SelfInitializerInLambdaTestc {\n    interface SAM {\n        void foo();\n    }\n\n    final SAM notInitialized = ()-> {\n        SAM simpleVariable = () -> notInitialized.foo();\n    };\n\n    final SAM notInitialized2 = ()-> {\n        SAM simpleVariable1 = () -> {\n            SAM simpleVariable2 = () -> {\n                SAM simpleVariable3 = () -> {\n                    SAM simpleVariable4 = () -> notInitialized2.foo();\n                };\n            };\n        };\n    };\n}\n");
        checkCompile(true, "SelfInitializerInLambdaTestc.out", "-XDrawDiagnostics", "SelfInitializerInLambdaTestc.java");
    }
}
