// OpenJDK 25 compiler fixture: test/langtools/tools/javac/patterns/T8314632.java
class Compile3901f330869cTest extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/patterns");
        fixture("T8314632.out",
                "T8314632.java:12:45: compiler.err.pattern.dominated\nT8314632.java:20:45: compiler.err.pattern.dominated\nT8314632.java:36:29: compiler.err.pattern.dominated\n3 errors");
        fixture("T8314632.java",
                "\n\n\n\n\n\n\npublic class T8314632 {\n    void test1(Object obj) {\n        switch (obj) {\n            case Float _ -> {}\n            case Integer _, CharSequence _, String _ when obj.hashCode() > 0 -> { } // error\n            default -> throw new IllegalStateException(\"Unexpected value: \" + obj);\n        }\n    }\n\n    void test2(Object obj) {\n        switch (obj) {\n            case Float _ -> {}\n            case Integer _, CharSequence _, String _ -> { }\n            default -> throw new IllegalStateException(\"Unexpected value: \" + obj); // error\n        }\n    }\n\n    void test3(Object obj) {\n        switch (obj) {\n            case Float _, CharSequence _ when obj.hashCode() > 0 -> { } // OK\n            case Integer _, String _     when obj.hashCode() > 0 -> { } // OK, since the previous case is guarded\n            default -> throw new IllegalStateException(\"Unexpected value: \" + obj);\n        }\n    }\n\n    void test4(Object obj) {\n        switch (obj) {\n            case Float _, CharSequence _ -> { } // OK\n            case Integer _, String _     when obj.hashCode() > 0 -> { } // error, since the previous case is unguarded\n            default -> throw new IllegalStateException(\"Unexpected value: \" + obj);\n        }\n    }\n}\n");
        checkCompile(true, "T8314632.out", "-XDrawDiagnostics", "T8314632.java");
    }
}
