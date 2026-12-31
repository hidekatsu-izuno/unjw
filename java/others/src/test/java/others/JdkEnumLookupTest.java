// SPDX-License-Identifier: Apache-2.0

package others;

import org.junit.jupiter.api.Test;

import static org.junit.jupiter.api.Assertions.*;

class JdkEnumLookupTest {
    @Test
    void java_awt_GraphicsDevice_WindowTranslucency() {
        var values = java.awt.GraphicsDevice.WindowTranslucency.values();
        assertNotSame(values, java.awt.GraphicsDevice.WindowTranslucency.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], java.awt.GraphicsDevice.WindowTranslucency.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> java.awt.GraphicsDevice.WindowTranslucency.valueOf("not-an-enum-name"));
    }

    @Test
    void java_awt_font_NumericShaper_Range() {
        var values = java.awt.font.NumericShaper.Range.values();
        assertNotSame(values, java.awt.font.NumericShaper.Range.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], java.awt.font.NumericShaper.Range.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> java.awt.font.NumericShaper.Range.valueOf("not-an-enum-name"));
    }

    @Test
    void java_io_ObjectInputFilter_Status() {
        var values = java.io.ObjectInputFilter.Status.values();
        assertNotSame(values, java.io.ObjectInputFilter.Status.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], java.io.ObjectInputFilter.Status.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> java.io.ObjectInputFilter.Status.valueOf("not-an-enum-name"));
    }

    @Test
    void java_lang_Character_UnicodeScript() {
        var values = java.lang.Character.UnicodeScript.values();
        assertNotSame(values, java.lang.Character.UnicodeScript.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], java.lang.Character.UnicodeScript.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> java.lang.Character.UnicodeScript.valueOf("not-an-enum-name"));
    }

    @Test
    void java_lang_ProcessBuilder_Redirect_Type() {
        var values = java.lang.ProcessBuilder.Redirect.Type.values();
        assertNotSame(values, java.lang.ProcessBuilder.Redirect.Type.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], java.lang.ProcessBuilder.Redirect.Type.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> java.lang.ProcessBuilder.Redirect.Type.valueOf("not-an-enum-name"));
    }

    @Test
    void java_lang_StackWalker_Option() {
        var values = java.lang.StackWalker.Option.values();
        assertNotSame(values, java.lang.StackWalker.Option.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], java.lang.StackWalker.Option.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> java.lang.StackWalker.Option.valueOf("not-an-enum-name"));
    }

    @Test
    void java_lang_System_Logger_Level() {
        var values = java.lang.System.Logger.Level.values();
        assertNotSame(values, java.lang.System.Logger.Level.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], java.lang.System.Logger.Level.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> java.lang.System.Logger.Level.valueOf("not-an-enum-name"));
    }

    @Test
    void java_lang_Thread_State() {
        var values = java.lang.Thread.State.values();
        assertNotSame(values, java.lang.Thread.State.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], java.lang.Thread.State.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> java.lang.Thread.State.valueOf("not-an-enum-name"));
    }

    @Test
    void java_lang_annotation_ElementType() {
        var values = java.lang.annotation.ElementType.values();
        assertNotSame(values, java.lang.annotation.ElementType.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], java.lang.annotation.ElementType.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> java.lang.annotation.ElementType.valueOf("not-an-enum-name"));
    }

    @Test
    void java_lang_classfile_AttributeMapper_AttributeStability() {
        var values = java.lang.classfile.AttributeMapper.AttributeStability.values();
        assertNotSame(values, java.lang.classfile.AttributeMapper.AttributeStability.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], java.lang.classfile.AttributeMapper.AttributeStability.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> java.lang.classfile.AttributeMapper.AttributeStability.valueOf("not-an-enum-name"));
    }

    @Test
    void java_lang_classfile_ClassFile_AttributesProcessingOption() {
        var values = java.lang.classfile.ClassFile.AttributesProcessingOption.values();
        assertNotSame(values, java.lang.classfile.ClassFile.AttributesProcessingOption.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], java.lang.classfile.ClassFile.AttributesProcessingOption.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> java.lang.classfile.ClassFile.AttributesProcessingOption.valueOf("not-an-enum-name"));
    }

    @Test
    void java_lang_classfile_ClassFile_DeadCodeOption() {
        var values = java.lang.classfile.ClassFile.DeadCodeOption.values();
        assertNotSame(values, java.lang.classfile.ClassFile.DeadCodeOption.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], java.lang.classfile.ClassFile.DeadCodeOption.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> java.lang.classfile.ClassFile.DeadCodeOption.valueOf("not-an-enum-name"));
    }

    @Test
    void java_lang_classfile_ClassFile_StackMapsOption() {
        var values = java.lang.classfile.ClassFile.StackMapsOption.values();
        assertNotSame(values, java.lang.classfile.ClassFile.StackMapsOption.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], java.lang.classfile.ClassFile.StackMapsOption.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> java.lang.classfile.ClassFile.StackMapsOption.valueOf("not-an-enum-name"));
    }

    @Test
    void java_lang_classfile_Opcode() {
        var values = java.lang.classfile.Opcode.values();
        assertNotSame(values, java.lang.classfile.Opcode.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], java.lang.classfile.Opcode.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> java.lang.classfile.Opcode.valueOf("not-an-enum-name"));
    }

    @Test
    void java_lang_classfile_Opcode_Kind() {
        var values = java.lang.classfile.Opcode.Kind.values();
        assertNotSame(values, java.lang.classfile.Opcode.Kind.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], java.lang.classfile.Opcode.Kind.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> java.lang.classfile.Opcode.Kind.valueOf("not-an-enum-name"));
    }

    @Test
    void java_lang_classfile_Signature_TypeArg_Bounded_WildcardIndicator() {
        var values = java.lang.classfile.Signature.TypeArg.Bounded.WildcardIndicator.values();
        assertNotSame(values, java.lang.classfile.Signature.TypeArg.Bounded.WildcardIndicator.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], java.lang.classfile.Signature.TypeArg.Bounded.WildcardIndicator.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> java.lang.classfile.Signature.TypeArg.Bounded.WildcardIndicator.valueOf("not-an-enum-name"));
    }

    @Test
    void java_lang_classfile_TypeAnnotation_TargetType() {
        var values = java.lang.classfile.TypeAnnotation.TargetType.values();
        assertNotSame(values, java.lang.classfile.TypeAnnotation.TargetType.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], java.lang.classfile.TypeAnnotation.TargetType.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> java.lang.classfile.TypeAnnotation.TargetType.valueOf("not-an-enum-name"));
    }

    @Test
    void java_lang_classfile_TypeAnnotation_TypePathComponent_Kind() {
        var values = java.lang.classfile.TypeAnnotation.TypePathComponent.Kind.values();
        assertNotSame(values, java.lang.classfile.TypeAnnotation.TypePathComponent.Kind.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], java.lang.classfile.TypeAnnotation.TypePathComponent.Kind.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> java.lang.classfile.TypeAnnotation.TypePathComponent.Kind.valueOf("not-an-enum-name"));
    }

    @Test
    void java_lang_classfile_TypeKind() {
        var values = java.lang.classfile.TypeKind.values();
        assertNotSame(values, java.lang.classfile.TypeKind.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], java.lang.classfile.TypeKind.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> java.lang.classfile.TypeKind.valueOf("not-an-enum-name"));
    }

    @Test
    void java_lang_classfile_attribute_StackMapFrameInfo_SimpleVerificationTypeInfo() {
        var values = java.lang.classfile.attribute.StackMapFrameInfo.SimpleVerificationTypeInfo.values();
        assertNotSame(values, java.lang.classfile.attribute.StackMapFrameInfo.SimpleVerificationTypeInfo.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], java.lang.classfile.attribute.StackMapFrameInfo.SimpleVerificationTypeInfo.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> java.lang.classfile.attribute.StackMapFrameInfo.SimpleVerificationTypeInfo.valueOf("not-an-enum-name"));
    }

    @Test
    void java_lang_invoke_VarHandle_AccessMode() {
        var values = java.lang.invoke.VarHandle.AccessMode.values();
        assertNotSame(values, java.lang.invoke.VarHandle.AccessMode.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], java.lang.invoke.VarHandle.AccessMode.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> java.lang.invoke.VarHandle.AccessMode.valueOf("not-an-enum-name"));
    }

    @Test
    void java_lang_management_MemoryType() {
        var values = java.lang.management.MemoryType.values();
        assertNotSame(values, java.lang.management.MemoryType.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], java.lang.management.MemoryType.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> java.lang.management.MemoryType.valueOf("not-an-enum-name"));
    }

    @Test
    void java_lang_module_ModuleDescriptor_Exports_Modifier() {
        var values = java.lang.module.ModuleDescriptor.Exports.Modifier.values();
        assertNotSame(values, java.lang.module.ModuleDescriptor.Exports.Modifier.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], java.lang.module.ModuleDescriptor.Exports.Modifier.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> java.lang.module.ModuleDescriptor.Exports.Modifier.valueOf("not-an-enum-name"));
    }

    @Test
    void java_lang_module_ModuleDescriptor_Modifier() {
        var values = java.lang.module.ModuleDescriptor.Modifier.values();
        assertNotSame(values, java.lang.module.ModuleDescriptor.Modifier.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], java.lang.module.ModuleDescriptor.Modifier.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> java.lang.module.ModuleDescriptor.Modifier.valueOf("not-an-enum-name"));
    }

    @Test
    void java_lang_module_ModuleDescriptor_Opens_Modifier() {
        var values = java.lang.module.ModuleDescriptor.Opens.Modifier.values();
        assertNotSame(values, java.lang.module.ModuleDescriptor.Opens.Modifier.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], java.lang.module.ModuleDescriptor.Opens.Modifier.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> java.lang.module.ModuleDescriptor.Opens.Modifier.valueOf("not-an-enum-name"));
    }

    @Test
    void java_lang_module_ModuleDescriptor_Requires_Modifier() {
        var values = java.lang.module.ModuleDescriptor.Requires.Modifier.values();
        assertNotSame(values, java.lang.module.ModuleDescriptor.Requires.Modifier.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], java.lang.module.ModuleDescriptor.Requires.Modifier.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> java.lang.module.ModuleDescriptor.Requires.Modifier.valueOf("not-an-enum-name"));
    }

    @Test
    void java_lang_reflect_AccessFlag() {
        var values = java.lang.reflect.AccessFlag.values();
        assertNotSame(values, java.lang.reflect.AccessFlag.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], java.lang.reflect.AccessFlag.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> java.lang.reflect.AccessFlag.valueOf("not-an-enum-name"));
    }

    @Test
    void java_lang_reflect_AccessFlag_Location() {
        var values = java.lang.reflect.AccessFlag.Location.values();
        assertNotSame(values, java.lang.reflect.AccessFlag.Location.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], java.lang.reflect.AccessFlag.Location.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> java.lang.reflect.AccessFlag.Location.valueOf("not-an-enum-name"));
    }

    @Test
    void java_lang_reflect_ClassFileFormatVersion() {
        var values = java.lang.reflect.ClassFileFormatVersion.values();
        assertNotSame(values, java.lang.reflect.ClassFileFormatVersion.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], java.lang.reflect.ClassFileFormatVersion.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> java.lang.reflect.ClassFileFormatVersion.valueOf("not-an-enum-name"));
    }

    @Test
    void java_net_Authenticator_RequestorType() {
        var values = java.net.Authenticator.RequestorType.values();
        assertNotSame(values, java.net.Authenticator.RequestorType.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], java.net.Authenticator.RequestorType.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> java.net.Authenticator.RequestorType.valueOf("not-an-enum-name"));
    }

    @Test
    void java_net_Proxy_Type() {
        var values = java.net.Proxy.Type.values();
        assertNotSame(values, java.net.Proxy.Type.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], java.net.Proxy.Type.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> java.net.Proxy.Type.valueOf("not-an-enum-name"));
    }

    @Test
    void java_net_StandardProtocolFamily() {
        var values = java.net.StandardProtocolFamily.values();
        assertNotSame(values, java.net.StandardProtocolFamily.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], java.net.StandardProtocolFamily.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> java.net.StandardProtocolFamily.valueOf("not-an-enum-name"));
    }

    @Test
    void java_net_http_HttpClient_Redirect() {
        var values = java.net.http.HttpClient.Redirect.values();
        assertNotSame(values, java.net.http.HttpClient.Redirect.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], java.net.http.HttpClient.Redirect.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> java.net.http.HttpClient.Redirect.valueOf("not-an-enum-name"));
    }

    @Test
    void java_net_http_HttpClient_Version() {
        var values = java.net.http.HttpClient.Version.values();
        assertNotSame(values, java.net.http.HttpClient.Version.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], java.net.http.HttpClient.Version.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> java.net.http.HttpClient.Version.valueOf("not-an-enum-name"));
    }

    @Test
    void java_nio_file_FileVisitOption() {
        var values = java.nio.file.FileVisitOption.values();
        assertNotSame(values, java.nio.file.FileVisitOption.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], java.nio.file.FileVisitOption.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> java.nio.file.FileVisitOption.valueOf("not-an-enum-name"));
    }

    @Test
    void java_nio_file_FileVisitResult() {
        var values = java.nio.file.FileVisitResult.values();
        assertNotSame(values, java.nio.file.FileVisitResult.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], java.nio.file.FileVisitResult.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> java.nio.file.FileVisitResult.valueOf("not-an-enum-name"));
    }

    @Test
    void java_nio_file_StandardCopyOption() {
        var values = java.nio.file.StandardCopyOption.values();
        assertNotSame(values, java.nio.file.StandardCopyOption.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], java.nio.file.StandardCopyOption.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> java.nio.file.StandardCopyOption.valueOf("not-an-enum-name"));
    }

    @Test
    void java_nio_file_attribute_AclEntryFlag() {
        var values = java.nio.file.attribute.AclEntryFlag.values();
        assertNotSame(values, java.nio.file.attribute.AclEntryFlag.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], java.nio.file.attribute.AclEntryFlag.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> java.nio.file.attribute.AclEntryFlag.valueOf("not-an-enum-name"));
    }

    @Test
    void java_nio_file_attribute_AclEntryPermission() {
        var values = java.nio.file.attribute.AclEntryPermission.values();
        assertNotSame(values, java.nio.file.attribute.AclEntryPermission.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], java.nio.file.attribute.AclEntryPermission.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> java.nio.file.attribute.AclEntryPermission.valueOf("not-an-enum-name"));
    }

    @Test
    void java_nio_file_attribute_AclEntryType() {
        var values = java.nio.file.attribute.AclEntryType.values();
        assertNotSame(values, java.nio.file.attribute.AclEntryType.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], java.nio.file.attribute.AclEntryType.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> java.nio.file.attribute.AclEntryType.valueOf("not-an-enum-name"));
    }

    @Test
    void java_nio_file_attribute_PosixFilePermission() {
        var values = java.nio.file.attribute.PosixFilePermission.values();
        assertNotSame(values, java.nio.file.attribute.PosixFilePermission.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], java.nio.file.attribute.PosixFilePermission.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> java.nio.file.attribute.PosixFilePermission.valueOf("not-an-enum-name"));
    }

    @Test
    void java_security_CryptoPrimitive() {
        var values = java.security.CryptoPrimitive.values();
        assertNotSame(values, java.security.CryptoPrimitive.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], java.security.CryptoPrimitive.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> java.security.CryptoPrimitive.valueOf("not-an-enum-name"));
    }

    @Test
    void java_security_DrbgParameters_Capability() {
        var values = java.security.DrbgParameters.Capability.values();
        assertNotSame(values, java.security.DrbgParameters.Capability.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], java.security.DrbgParameters.Capability.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> java.security.DrbgParameters.Capability.valueOf("not-an-enum-name"));
    }

    @Test
    void java_security_cert_CRLReason() {
        var values = java.security.cert.CRLReason.values();
        assertNotSame(values, java.security.cert.CRLReason.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], java.security.cert.CRLReason.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> java.security.cert.CRLReason.valueOf("not-an-enum-name"));
    }

    @Test
    void java_security_cert_CertPathValidatorException_BasicReason() {
        var values = java.security.cert.CertPathValidatorException.BasicReason.values();
        assertNotSame(values, java.security.cert.CertPathValidatorException.BasicReason.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], java.security.cert.CertPathValidatorException.BasicReason.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> java.security.cert.CertPathValidatorException.BasicReason.valueOf("not-an-enum-name"));
    }

    @Test
    void java_security_cert_PKIXReason() {
        var values = java.security.cert.PKIXReason.values();
        assertNotSame(values, java.security.cert.PKIXReason.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], java.security.cert.PKIXReason.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> java.security.cert.PKIXReason.valueOf("not-an-enum-name"));
    }

    @Test
    void java_security_cert_PKIXRevocationChecker_Option() {
        var values = java.security.cert.PKIXRevocationChecker.Option.values();
        assertNotSame(values, java.security.cert.PKIXRevocationChecker.Option.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], java.security.cert.PKIXRevocationChecker.Option.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> java.security.cert.PKIXRevocationChecker.Option.valueOf("not-an-enum-name"));
    }

    @Test
    void java_sql_ClientInfoStatus() {
        var values = java.sql.ClientInfoStatus.values();
        assertNotSame(values, java.sql.ClientInfoStatus.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], java.sql.ClientInfoStatus.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> java.sql.ClientInfoStatus.valueOf("not-an-enum-name"));
    }

    @Test
    void java_sql_JDBCType() {
        var values = java.sql.JDBCType.values();
        assertNotSame(values, java.sql.JDBCType.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], java.sql.JDBCType.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> java.sql.JDBCType.valueOf("not-an-enum-name"));
    }

    @Test
    void java_sql_PseudoColumnUsage() {
        var values = java.sql.PseudoColumnUsage.values();
        assertNotSame(values, java.sql.PseudoColumnUsage.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], java.sql.PseudoColumnUsage.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> java.sql.PseudoColumnUsage.valueOf("not-an-enum-name"));
    }

    @Test
    void java_sql_RowIdLifetime() {
        var values = java.sql.RowIdLifetime.values();
        assertNotSame(values, java.sql.RowIdLifetime.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], java.sql.RowIdLifetime.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> java.sql.RowIdLifetime.valueOf("not-an-enum-name"));
    }

    @Test
    void java_text_ListFormat_Style() {
        var values = java.text.ListFormat.Style.values();
        assertNotSame(values, java.text.ListFormat.Style.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], java.text.ListFormat.Style.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> java.text.ListFormat.Style.valueOf("not-an-enum-name"));
    }

    @Test
    void java_text_ListFormat_Type() {
        var values = java.text.ListFormat.Type.values();
        assertNotSame(values, java.text.ListFormat.Type.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], java.text.ListFormat.Type.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> java.text.ListFormat.Type.valueOf("not-an-enum-name"));
    }

    @Test
    void java_text_Normalizer_Form() {
        var values = java.text.Normalizer.Form.values();
        assertNotSame(values, java.text.Normalizer.Form.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], java.text.Normalizer.Form.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> java.text.Normalizer.Form.valueOf("not-an-enum-name"));
    }

    @Test
    void java_text_NumberFormat_Style() {
        var values = java.text.NumberFormat.Style.values();
        assertNotSame(values, java.text.NumberFormat.Style.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], java.text.NumberFormat.Style.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> java.text.NumberFormat.Style.valueOf("not-an-enum-name"));
    }

    @Test
    void java_time_DayOfWeek() {
        var values = java.time.DayOfWeek.values();
        assertNotSame(values, java.time.DayOfWeek.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], java.time.DayOfWeek.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> java.time.DayOfWeek.valueOf("not-an-enum-name"));
    }

    @Test
    void java_time_Month() {
        var values = java.time.Month.values();
        assertNotSame(values, java.time.Month.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], java.time.Month.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> java.time.Month.valueOf("not-an-enum-name"));
    }

    @Test
    void java_time_chrono_HijrahEra() {
        var values = java.time.chrono.HijrahEra.values();
        assertNotSame(values, java.time.chrono.HijrahEra.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], java.time.chrono.HijrahEra.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> java.time.chrono.HijrahEra.valueOf("not-an-enum-name"));
    }

    @Test
    void java_time_chrono_MinguoEra() {
        var values = java.time.chrono.MinguoEra.values();
        assertNotSame(values, java.time.chrono.MinguoEra.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], java.time.chrono.MinguoEra.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> java.time.chrono.MinguoEra.valueOf("not-an-enum-name"));
    }

    @Test
    void java_time_chrono_ThaiBuddhistEra() {
        var values = java.time.chrono.ThaiBuddhistEra.values();
        assertNotSame(values, java.time.chrono.ThaiBuddhistEra.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], java.time.chrono.ThaiBuddhistEra.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> java.time.chrono.ThaiBuddhistEra.valueOf("not-an-enum-name"));
    }

    @Test
    void java_time_temporal_ChronoField() {
        var values = java.time.temporal.ChronoField.values();
        assertNotSame(values, java.time.temporal.ChronoField.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], java.time.temporal.ChronoField.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> java.time.temporal.ChronoField.valueOf("not-an-enum-name"));
    }

    @Test
    void java_time_temporal_ChronoUnit() {
        var values = java.time.temporal.ChronoUnit.values();
        assertNotSame(values, java.time.temporal.ChronoUnit.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], java.time.temporal.ChronoUnit.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> java.time.temporal.ChronoUnit.valueOf("not-an-enum-name"));
    }

    @Test
    void java_util_Formatter_BigDecimalLayoutForm() {
        var values = java.util.Formatter.BigDecimalLayoutForm.values();
        assertNotSame(values, java.util.Formatter.BigDecimalLayoutForm.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], java.util.Formatter.BigDecimalLayoutForm.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> java.util.Formatter.BigDecimalLayoutForm.valueOf("not-an-enum-name"));
    }

    @Test
    void java_util_Locale_FilteringMode() {
        var values = java.util.Locale.FilteringMode.values();
        assertNotSame(values, java.util.Locale.FilteringMode.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], java.util.Locale.FilteringMode.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> java.util.Locale.FilteringMode.valueOf("not-an-enum-name"));
    }

    @Test
    void java_util_Locale_IsoCountryCode() {
        var values = java.util.Locale.IsoCountryCode.values();
        assertNotSame(values, java.util.Locale.IsoCountryCode.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], java.util.Locale.IsoCountryCode.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> java.util.Locale.IsoCountryCode.valueOf("not-an-enum-name"));
    }

    @Test
    void java_util_concurrent_Future_State() {
        var values = java.util.concurrent.Future.State.values();
        assertNotSame(values, java.util.concurrent.Future.State.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], java.util.concurrent.Future.State.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> java.util.concurrent.Future.State.valueOf("not-an-enum-name"));
    }

    @Test
    void java_util_concurrent_TimeUnit() {
        var values = java.util.concurrent.TimeUnit.values();
        assertNotSame(values, java.util.concurrent.TimeUnit.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], java.util.concurrent.TimeUnit.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> java.util.concurrent.TimeUnit.valueOf("not-an-enum-name"));
    }

    @Test
    void java_util_stream_Collector_Characteristics() {
        var values = java.util.stream.Collector.Characteristics.values();
        assertNotSame(values, java.util.stream.Collector.Characteristics.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], java.util.stream.Collector.Characteristics.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> java.util.stream.Collector.Characteristics.valueOf("not-an-enum-name"));
    }

    @Test
    void javax_lang_model_SourceVersion() {
        var values = javax.lang.model.SourceVersion.values();
        assertNotSame(values, javax.lang.model.SourceVersion.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], javax.lang.model.SourceVersion.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> javax.lang.model.SourceVersion.valueOf("not-an-enum-name"));
    }

    @Test
    void javax_lang_model_element_ElementKind() {
        var values = javax.lang.model.element.ElementKind.values();
        assertNotSame(values, javax.lang.model.element.ElementKind.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], javax.lang.model.element.ElementKind.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> javax.lang.model.element.ElementKind.valueOf("not-an-enum-name"));
    }

    @Test
    void javax_lang_model_element_Modifier() {
        var values = javax.lang.model.element.Modifier.values();
        assertNotSame(values, javax.lang.model.element.Modifier.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], javax.lang.model.element.Modifier.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> javax.lang.model.element.Modifier.valueOf("not-an-enum-name"));
    }

    @Test
    void javax_lang_model_element_ModuleElement_DirectiveKind() {
        var values = javax.lang.model.element.ModuleElement.DirectiveKind.values();
        assertNotSame(values, javax.lang.model.element.ModuleElement.DirectiveKind.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], javax.lang.model.element.ModuleElement.DirectiveKind.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> javax.lang.model.element.ModuleElement.DirectiveKind.valueOf("not-an-enum-name"));
    }

    @Test
    void javax_lang_model_element_NestingKind() {
        var values = javax.lang.model.element.NestingKind.values();
        assertNotSame(values, javax.lang.model.element.NestingKind.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], javax.lang.model.element.NestingKind.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> javax.lang.model.element.NestingKind.valueOf("not-an-enum-name"));
    }

    @Test
    void javax_lang_model_type_TypeKind() {
        var values = javax.lang.model.type.TypeKind.values();
        assertNotSame(values, javax.lang.model.type.TypeKind.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], javax.lang.model.type.TypeKind.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> javax.lang.model.type.TypeKind.valueOf("not-an-enum-name"));
    }

    @Test
    void javax_lang_model_util_Elements_DocCommentKind() {
        var values = javax.lang.model.util.Elements.DocCommentKind.values();
        assertNotSame(values, javax.lang.model.util.Elements.DocCommentKind.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], javax.lang.model.util.Elements.DocCommentKind.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> javax.lang.model.util.Elements.DocCommentKind.valueOf("not-an-enum-name"));
    }

    @Test
    void javax_lang_model_util_Elements_Origin() {
        var values = javax.lang.model.util.Elements.Origin.values();
        assertNotSame(values, javax.lang.model.util.Elements.Origin.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], javax.lang.model.util.Elements.Origin.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> javax.lang.model.util.Elements.Origin.valueOf("not-an-enum-name"));
    }

    @Test
    void javax_net_ssl_SSLEngineResult_HandshakeStatus() {
        var values = javax.net.ssl.SSLEngineResult.HandshakeStatus.values();
        assertNotSame(values, javax.net.ssl.SSLEngineResult.HandshakeStatus.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], javax.net.ssl.SSLEngineResult.HandshakeStatus.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> javax.net.ssl.SSLEngineResult.HandshakeStatus.valueOf("not-an-enum-name"));
    }

    @Test
    void javax_net_ssl_SSLEngineResult_Status() {
        var values = javax.net.ssl.SSLEngineResult.Status.values();
        assertNotSame(values, javax.net.ssl.SSLEngineResult.Status.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], javax.net.ssl.SSLEngineResult.Status.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> javax.net.ssl.SSLEngineResult.Status.valueOf("not-an-enum-name"));
    }

    @Test
    void javax_tools_Diagnostic_Kind() {
        var values = javax.tools.Diagnostic.Kind.values();
        assertNotSame(values, javax.tools.Diagnostic.Kind.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], javax.tools.Diagnostic.Kind.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> javax.tools.Diagnostic.Kind.valueOf("not-an-enum-name"));
    }

    @Test
    void javax_tools_DocumentationTool_Location() {
        var values = javax.tools.DocumentationTool.Location.values();
        assertNotSame(values, javax.tools.DocumentationTool.Location.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], javax.tools.DocumentationTool.Location.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> javax.tools.DocumentationTool.Location.valueOf("not-an-enum-name"));
    }

    @Test
    void javax_tools_JavaFileObject_Kind() {
        var values = javax.tools.JavaFileObject.Kind.values();
        assertNotSame(values, javax.tools.JavaFileObject.Kind.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], javax.tools.JavaFileObject.Kind.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> javax.tools.JavaFileObject.Kind.valueOf("not-an-enum-name"));
    }

    @Test
    void javax_tools_StandardLocation() {
        var values = javax.tools.StandardLocation.values();
        assertNotSame(values, javax.tools.StandardLocation.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], javax.tools.StandardLocation.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> javax.tools.StandardLocation.valueOf("not-an-enum-name"));
    }

    @Test
    void javax_xml_catalog_CatalogResolver_NotFoundAction() {
        var values = javax.xml.catalog.CatalogResolver.NotFoundAction.values();
        assertNotSame(values, javax.xml.catalog.CatalogResolver.NotFoundAction.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], javax.xml.catalog.CatalogResolver.NotFoundAction.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> javax.xml.catalog.CatalogResolver.NotFoundAction.valueOf("not-an-enum-name"));
    }

    @Test
    void javax_xml_xpath_XPathEvaluationResult_XPathResultType() {
        var values = javax.xml.xpath.XPathEvaluationResult.XPathResultType.values();
        assertNotSame(values, javax.xml.xpath.XPathEvaluationResult.XPathResultType.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], javax.xml.xpath.XPathEvaluationResult.XPathResultType.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> javax.xml.xpath.XPathEvaluationResult.XPathResultType.valueOf("not-an-enum-name"));
    }
}
