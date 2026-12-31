// SPDX-License-Identifier: Apache-2.0

package others;

import java.util.*;

import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

@SuppressWarnings({"unchecked", "rawtypes", "deprecation", "removal"})
class LanguageScenarioTest {

    @Test
    void caseCharSequenceIsEmpty1099() throws Exception {
        java.lang.CharSequence value = "alpha";
        assertEquals(false, value.isEmpty());
    }

    @Test
    void caseClassComponentType1873() throws Exception {
        java.lang.Class value = String.class;
        assertNull(value.componentType());
    }

    @Test
    void caseModuleGetAnnotations2406() throws Exception {
        java.lang.Module value = String.class.getModule();
        assertEquals("[[]]", java.util.Arrays.deepToString(new Object[]{value.getAnnotations()}));
    }

    @Test
    void caseModuleGetDeclaredAnnotations2407() throws Exception {
        java.lang.Module value = String.class.getModule();
        assertEquals("[[]]", java.util.Arrays.deepToString(new Object[]{value.getDeclaredAnnotations()}));
    }

    @Test
    void caseModuleToString2409() throws Exception {
        java.lang.Module value = String.class.getModule();
        assertEquals("module java.base", value.toString());
    }

    @Test
    void casePackageToString2496() throws Exception {
        java.lang.Package value = String.class.getPackage();
        assertEquals("package java.lang", value.toString());
    }

    @Test
    void casePackageGetAnnotations2500() throws Exception {
        java.lang.Package value = String.class.getPackage();
        assertEquals("[[]]", java.util.Arrays.deepToString(new Object[]{value.getAnnotations()}));
    }

    @Test
    void casePackageGetDeclaredAnnotations2503() throws Exception {
        java.lang.Package value = String.class.getPackage();
        assertEquals("[[]]", java.util.Arrays.deepToString(new Object[]{value.getDeclaredAnnotations()}));
    }

    @Test
    void caseRuntimeVersionInterim2633() throws Exception {
        java.lang.Runtime.Version value = Runtime.Version.parse("25.0.2");
        assertEquals(0, value.interim());
    }

    @Test
    void caseRuntimeVersionUpdate2634() throws Exception {
        java.lang.Runtime.Version value = Runtime.Version.parse("25.0.2");
        assertEquals(2, value.update());
    }

    @Test
    void caseRuntimeVersionMajor2636() throws Exception {
        java.lang.Runtime.Version value = Runtime.Version.parse("25.0.2");
        assertEquals(25, value.major());
    }

    @Test
    void caseRuntimeVersionMinor2637() throws Exception {
        java.lang.Runtime.Version value = Runtime.Version.parse("25.0.2");
        assertEquals(0, value.minor());
    }

    @Test
    void caseRuntimeVersionSecurity2638() throws Exception {
        java.lang.Runtime.Version value = Runtime.Version.parse("25.0.2");
        assertEquals(2, value.security());
    }

    @Test
    void caseStringBufferCompareTo3019() throws Exception {
        java.lang.StringBuffer value = new StringBuffer("alpha");
        assertEquals(5, value.compareTo(new StringBuffer()));
    }

    @Test
    void caseStringBufferAppend3037() throws Exception {
        java.lang.StringBuffer value = new StringBuffer("alpha");
        assertEquals("alphaAAA", value.append(new char[]{'A', 'A', 'A'}).toString());
    }

    @Test
    void caseStringBufferAppend3043() throws Exception {
        java.lang.StringBuffer value = new StringBuffer("alpha");
        assertEquals("alpha1", value.append(1L).toString());
    }

    @Test
    void caseStringBufferAppend3045() throws Exception {
        java.lang.StringBuffer value = new StringBuffer("alpha");
        assertEquals("alpha2.5", value.append(2.5d).toString());
    }

    @Test
    void caseStringBufferRepeat3069() throws Exception {
        java.lang.StringBuffer value = new StringBuffer("alpha");
        assertEquals("alpha\u0001", value.repeat(1, 1).toString());
    }

    @Test
    void caseStringBufferRepeat3070() throws Exception {
        java.lang.StringBuffer value = new StringBuffer("alpha");
        assertEquals("alphaone", value.repeat("one", 1).toString());
    }

    @Test
    void caseStringBuilderCompareTo3077() throws Exception {
        java.lang.StringBuilder value = new StringBuilder("alpha");
        assertEquals(0, value.compareTo(new StringBuilder("alpha")));
    }

    @Test
    void caseStringBuilderRepeat3112() throws Exception {
        java.lang.StringBuilder value = new StringBuilder("alpha");
        assertEquals("alpha\u0001", value.repeat(1, 1).toString());
    }

    @Test
    void caseStringBuilderRepeat3113() throws Exception {
        java.lang.StringBuilder value = new StringBuilder("alpha");
        assertEquals("alphaone", value.repeat("one", 1).toString());
    }

    @Test
    void caseClassDescOfInternalName5253() throws Exception {
        assertEquals("ClassOrInterfaceDesc[one]", java.lang.constant.ClassDesc.ofInternalName("one").toString());
    }

    @Test
    void caseMethodHandlesLookupToString5861() throws Exception {
        java.lang.invoke.MethodHandles.Lookup value = java.lang.invoke.MethodHandles.publicLookup();
        assertEquals("java.lang.Object/publicLookup", value.toString());
    }

    @Test
    void caseMethodTypeToString5920() throws Exception {
        java.lang.invoke.MethodType value = java.lang.invoke.MethodType.methodType(int.class,String.class);
        assertEquals("(String)int", value.toString());
    }

    @Test
    void caseModuleDescriptorAccessFlags6094() throws Exception {
        java.lang.module.ModuleDescriptor value = java.lang.module.ModuleDescriptor.newModule("sample").build();
        assertEquals(0, value.accessFlags().size());
    }

    @Test
    void caseModuleDescriptorCompareTo6107() throws Exception {
        java.lang.module.ModuleDescriptor value = java.lang.module.ModuleDescriptor.newModule("sample").build();
        assertEquals(0, value.compareTo(java.lang.module.ModuleDescriptor.newModule("sample").build()));
    }

    @Test
    void caseModuleDescriptorRead6116() throws Exception {
        assertThrows(java.lang.module.InvalidModuleDescriptorException.class, () -> java.lang.module.ModuleDescriptor.read(new java.io.ByteArrayInputStream(new byte[]{1,2,3,4})));
    }

    @Test
    void caseModuleDescriptorBuilderExports6125() throws Exception {
        java.lang.module.ModuleDescriptor.Builder value = java.lang.module.ModuleDescriptor.newModule("sample");
        assertThrows(java.lang.IllegalArgumentException.class, () -> value.exports(java.util.Set.of(), "one", java.util.Set.of()));
    }

    @Test
    void caseModuleDescriptorBuilderOpens6130() throws Exception {
        java.lang.module.ModuleDescriptor.Builder value = java.lang.module.ModuleDescriptor.newModule("sample");
        assertThrows(java.lang.IllegalArgumentException.class, () -> value.opens(java.util.Set.of(), "one", java.util.Set.of()));
    }

    @Test
    void caseModuleDescriptorBuilderOpens6132() throws Exception {
        java.lang.module.ModuleDescriptor.Builder value = java.lang.module.ModuleDescriptor.newModule("sample");
        assertThrows(java.lang.IllegalArgumentException.class, () -> value.opens("one", java.util.Set.of()));
    }

    @Test
    void caseConstructorGetGenericExceptionTypes6424() throws Exception {
        java.lang.reflect.Constructor value = String.class.getConstructor();
        assertEquals("[[]]", java.util.Arrays.deepToString(new Object[]{value.getGenericExceptionTypes()}));
    }

    @Test
    void caseConstructorToString6427() throws Exception {
        java.lang.reflect.Constructor value = String.class.getConstructor();
        assertEquals("public java.lang.String()", value.toString());
    }

    @Test
    void caseConstructorIsVarArgs6430() throws Exception {
        java.lang.reflect.Constructor value = String.class.getConstructor();
        assertEquals(false, value.isVarArgs());
    }

    @Test
    void caseConstructorIsSynthetic6431() throws Exception {
        java.lang.reflect.Constructor value = String.class.getConstructor();
        assertEquals(false, value.isSynthetic());
    }

    @Test
    void caseConstructorGetDeclaredAnnotations6433() throws Exception {
        java.lang.reflect.Constructor value = String.class.getConstructor();
        assertEquals("[[]]", java.util.Arrays.deepToString(new Object[]{value.getDeclaredAnnotations()}));
    }

    @Test
    void caseExecutableGetDeclaringClass6438() throws Exception {
        java.lang.reflect.Executable value = String.class.getMethod("isEmpty");
        assertEquals(java.lang.String.class, value.getDeclaringClass());
    }

    @Test
    void caseExecutableIsSynthetic6451() throws Exception {
        java.lang.reflect.Executable value = String.class.getMethod("isEmpty");
        assertEquals(false, value.isSynthetic());
    }

    @Test
    void caseExecutableGetDeclaredAnnotations6455() throws Exception {
        java.lang.reflect.Executable value = String.class.getMethod("isEmpty");
        assertEquals("[[]]", java.util.Arrays.deepToString(new Object[]{value.getDeclaredAnnotations()}));
    }

    @Test
    void caseFieldAccessFlags6465() throws Exception {
        java.lang.reflect.Field value = Integer.class.getField("MAX_VALUE");
        assertEquals(3, value.accessFlags().size());
    }

    @Test
    void caseFieldGetByte6476() throws Exception {
        java.lang.reflect.Field value = Integer.class.getField("MAX_VALUE");
        assertThrows(java.lang.IllegalArgumentException.class, () -> value.getByte("one"));
    }

    @Test
    void caseFieldGetChar6477() throws Exception {
        java.lang.reflect.Field value = Integer.class.getField("MAX_VALUE");
        assertThrows(java.lang.IllegalArgumentException.class, () -> value.getChar("one"));
    }

    @Test
    void caseFieldGetFloat6481() throws Exception {
        java.lang.reflect.Field value = Integer.class.getField("MAX_VALUE");
        assertEquals(2.1474836E9f, value.getFloat("one"));
    }

    @Test
    void caseParameterToString6592() throws Exception {
        java.lang.reflect.Parameter value = String.class.getMethod("charAt",int.class).getParameters()[0];
        assertEquals("int arg0", value.toString());
    }

    @Test
    void caseParameterGetModifiers6594() throws Exception {
        java.lang.reflect.Parameter value = String.class.getMethod("charAt",int.class).getParameters()[0];
        assertEquals(0, value.getModifiers());
    }

    @Test
    void caseParameterAccessFlags6595() throws Exception {
        java.lang.reflect.Parameter value = String.class.getMethod("charAt",int.class).getParameters()[0];
        assertEquals(0, value.accessFlags().size());
    }

    @Test
    void caseParameterIsImplicit6600() throws Exception {
        java.lang.reflect.Parameter value = String.class.getMethod("charAt",int.class).getParameters()[0];
        assertEquals(false, value.isImplicit());
    }

    @Test
    void caseParameterIsSynthetic6601() throws Exception {
        java.lang.reflect.Parameter value = String.class.getMethod("charAt",int.class).getParameters()[0];
        assertEquals(false, value.isSynthetic());
    }

    @Test
    void caseParameterGetAnnotations6608() throws Exception {
        java.lang.reflect.Parameter value = String.class.getMethod("charAt",int.class).getParameters()[0];
        assertEquals("[[]]", java.util.Arrays.deepToString(new Object[]{value.getAnnotations()}));
    }
}
