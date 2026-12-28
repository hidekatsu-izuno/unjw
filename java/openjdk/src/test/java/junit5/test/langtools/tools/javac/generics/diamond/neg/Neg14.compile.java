// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/diamond/neg/Neg14.java
class Compile50cd5f9130faTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics/diamond/neg");
        fixture("Neg14.out",
                "Neg14.java:36:23: compiler.err.does.not.override.abstract: compiler.misc.anonymous.class: Neg14$3, foo(), Neg14.A\nNeg14.java:40:24: compiler.err.does.not.override.abstract: compiler.misc.anonymous.class: Neg14$4, foo(), Neg14.A\nNeg14.java:44:13: compiler.err.abstract.cant.be.instantiated: Neg14.A\nNeg14.java:47:14: compiler.err.abstract.cant.be.instantiated: Neg14.A\n4 errors\n");
        fixture("Neg14.java",
                "\n\n\n\n\n\n\n\n\nclass Neg14 {\n\n    static interface A<T> {\n        void foo();\n    }\n\n    static void foo(A<String> as) {}\n\n    public static void meth() {\n\n        // Method invocation context - good <>(){}\n        foo(new A<>() {\n            public void foo() {}\n        });\n\n        // Assignment context - good <>(){}\n        A<?> aq = new A<>() {\n            public void foo() {}\n        };\n\n        // When the anonymous type subtypes an interface but is missing definitions for\n        // abstract methods, expect no overload resolution error, but an attribution error\n        // while attributing anonymous class body.\n\n\n        // Method invocation context - bad <>(){}\n        foo(new A<>() {\n        });\n\n        // Assignment invocation context - bad <>(){}\n        aq = new A<>() {\n        };\n\n        // Method invocation context - bad <>()\n        foo(new A<>());\n\n        // Assignment invocation context - bad <>()\n        aq = new A<>();\n    }\n}\n");
        checkCompile(true, "Neg14.out", "Neg14.java", "-XDrawDiagnostics");
    }
}
