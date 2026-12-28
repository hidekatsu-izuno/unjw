// OpenJDK 25 compiler fixture: test/langtools/tools/javac/lambda/self_initializer/T8024809/SelfInitializerInLambdaTesta.java
class Compiled45a28fd27f1Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/lambda/self_initializer/T8024809");
        fixture("SelfInitializerInLambdaTesta.out",
                "SelfInitializerInLambdaTesta.java:10:48: compiler.err.illegal.self.ref\nSelfInitializerInLambdaTesta.java:15:28: compiler.err.illegal.self.ref\nSelfInitializerInLambdaTesta.java:21:32: compiler.err.illegal.self.ref\nSelfInitializerInLambdaTesta.java:26:28: compiler.err.illegal.self.ref\nSelfInitializerInLambdaTesta.java:34:32: compiler.err.illegal.self.ref\nSelfInitializerInLambdaTesta.java:39:32: compiler.err.illegal.self.ref\n6 errors\n");
        fixture("SelfInitializerInLambdaTesta.java",
                "\n\n\n\n\n\n\npublic class SelfInitializerInLambdaTesta {\n\n    final Runnable r1 = ()->System.out.println(r1);\n\n    final Object lock = new Object();\n\n    final Runnable r2 = ()->{\n        System.out.println(r2);\n        synchronized (lock){}\n    };\n\n    final Runnable r3 = ()->{\n        synchronized (lock){\n            System.out.println(r3);\n        }\n    };\n\n    final Runnable r4 = ()->{\n        System.out.println(r4);\n    };\n\n    interface SAM {\n        int m(String s);\n    }\n\n    final SAM s1 = (String s)->{\n        System.out.println(s + s1.toString());\n        return 0;\n    };\n\n    final SAM s2 = (s)->{\n        System.out.println(s + s2.toString());\n        return 0;\n    };\n}\n");
        checkCompile(true, "SelfInitializerInLambdaTesta.out", "-XDrawDiagnostics", "SelfInitializerInLambdaTesta.java");
    }
}
