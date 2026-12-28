// OpenJDK 25 compiler fixture: test/langtools/tools/javac/TryWithResources/ResourceRedecl.java
class Compile9b9768665856Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/TryWithResources");
        fixture("ResourceRedecl.out",
                "ResourceRedecl.java:19:20: compiler.err.already.defined: kindname.variable, exParam1, kindname.method, test()\nResourceRedecl.java:20:42: compiler.err.already.defined: kindname.variable, exParam1, kindname.method, test()\nResourceRedecl.java:21:24: compiler.err.already.defined: kindname.variable, exParam1, kindname.method, test()\nResourceRedecl.java:22:34: compiler.err.already.defined: kindname.variable, exParam1, kindname.method, test()\nResourceRedecl.java:29:20: compiler.err.already.defined: kindname.variable, exParam2, kindname.method, test()\nResourceRedecl.java:31:34: compiler.err.already.defined: kindname.variable, exParam2, kindname.method, test()\n6 errors\n");
        fixture("ResourceRedecl.java",
                "\n\n\n\n\n\n\n\nimport java.io.*;\n\npublic class ResourceRedecl {\n\n    public void test() {\n        // compiler error if name of an exception param is redeclared within the Block of the catch clause as a local var;\n        // or as an exception param of a catch clause in a try statement;\n        // or as a resource in a try-with-resources statement\n        try {\n        } catch (Exception exParam1) {\n            Object exParam1 = new Object();\n            try (java.io.FileInputStream exParam1 = new java.io.FileInputStream(\"foo.txt\")) {\n                Object exParam1 = new Object();\n            } catch (IOException exParam1) {\n            }\n        }\n\n        // compiler error if resource is redeclared within the try Block as a local var\n        // or as an exception param of a catch clause in a try statement\n        try (java.io.FileInputStream exParam2 = new java.io.FileInputStream(\"bar.txt\")) {\n            Object exParam2 = new Object();\n            try (BufferedReader br = new BufferedReader(new FileReader(\"zee.txt\"))) {\n            } catch (IOException exParam2) {\n            }\n        } catch (Exception ex) {\n        }\n    }\n}\n\n");
        checkCompile(true, "ResourceRedecl.out", "-XDrawDiagnostics", "ResourceRedecl.java");
    }
}
