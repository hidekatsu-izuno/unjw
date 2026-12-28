// OpenJDK 25 compiler fixture: test/langtools/tools/javac/modules/T8159439/NPEForModuleInfoWithNonZeroSuperClassTest.java
class Compile1cf6a5fd3337Test extends openjdk.CompilerCase {
    @org.junit.jupiter.api.Test
    void compile() throws Exception {
        prepare("test/langtools/tools/javac/modules/T8159439");
        fixture("NPEForModuleInfoWithNonZeroSuperClassTest.out",
                "- compiler.err.cant.access: <error>.module-info, (compiler.misc.bad.class.file.header: module-info.class, (compiler.misc.bad.const.pool.index: module-info.class, 15, 10))\n1 error\n");
        fixture("NPEForModuleInfoWithNonZeroSuperClassTest.java",
                "\n\n\n\n\n\n\n\nclass NPEForModuleInfoWithNonZeroSuperClassTest {}\n");
        fixture("module-info.jcod", "module mod {\n  0xCAFEBABE;\n  0; // minor version\n  53; // version\n  [] { // Constant Pool\n    ; // first element is empty\n    Utf8 \"mod/module-info\"; // #1\n    class #1; // #2\n    Utf8 \"java/lang/Object\"; // #3\n    class #3; // #4\n    Utf8 \"java.base\"; // #5\n    Utf8 \"pkg\"; // #6\n    Utf8 \"Module\"; // #7\n    Utf8 \"Version\"; // #8\n    Utf8 \"6.0\"; // #9\n  } // Constant Pool\n\n  0x8000; // access\n  #2;// this_cpx\n  #4;// super_cpx\n\n  [] { // Interfaces\n  } // Interfaces\n\n  [] { // fields\n  } // fields\n\n  [] { // methods\n  } // methods\n\n  [] { // Attributes\n    Attr(#7) { // Module\n      [] { // requires\n        #5 0x8020;\n      } // requires\n\n      [] { // exports\n        #6\n        [] { // to\n        }; // end to\n      } // exports\n\n      [] { // uses\n      } // uses\n\n      [] { // provides\n      } // provides\n\n    } // end Module\n    ;\n    Attr(#8) { // Version\n      0x0009;\n    } // end Version\n  } // Attributes\n} // end module mod\n");
        assemble("jcoder", "module-info.jcod");
        checkCompile(true, "NPEForModuleInfoWithNonZeroSuperClassTest.out", "-XDrawDiagnostics", "NPEForModuleInfoWithNonZeroSuperClassTest.java");
    }
}
