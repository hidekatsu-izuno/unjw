// OpenJDK 25 compiler fixture: test/langtools/tools/javac/generics/CatchTyparam.java
class Compile297c4c771474Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/generics");
        fixture("CatchTyparam.out",
                "CatchTyparam.java:14:18: compiler.err.type.found.req: (compiler.misc.type.parameter: T), (compiler.misc.type.req.class)\nCatchTyparam.java:15:18: compiler.err.type.found.req: (compiler.misc.type.parameter: U), (compiler.misc.type.req.class)\n2 errors\n");
        fixture("CatchTyparam.java",
                "\n\n\n\n\n\n\n\n\nclass J {\n    <T extends Error, U extends Error> void foo() {\n        try {\n            int i = 12;\n        } catch (T ex) {\n        } catch (U ex) {\n        }\n    }\n}\n");
        checkCompile(true, "CatchTyparam.out", "-XDrawDiagnostics", "CatchTyparam.java");
    }
}
