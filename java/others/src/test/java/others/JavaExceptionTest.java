// SPDX-License-Identifier: Apache-2.0

package others;

import org.junit.jupiter.api.Test;

import static org.junit.jupiter.api.Assertions.*;

class JavaExceptionTest {
    @Test
    void java_beans_IntrospectionException() {
        assertEquals("detail", new java.beans.IntrospectionException("detail").getMessage());
    }

    @Test
    void java_io_CharConversionException() {
        assertEquals("detail", new java.io.CharConversionException("detail").getMessage());
        assertNull(new java.io.CharConversionException().getCause());
    }

    @Test
    void java_io_EOFException() {
        assertNull(new java.io.EOFException().getCause());
    }

    @Test
    void java_io_FileNotFoundException() {
        assertEquals("detail", new java.io.FileNotFoundException("detail").getMessage());
        assertNull(new java.io.FileNotFoundException().getCause());
    }

    @Test
    void java_io_IOError() {
        Throwable cause = new IllegalStateException("nested");
        assertSame(cause, new java.io.IOError(cause).getCause());
    }

    @Test
    void java_io_NotActiveException() {
        assertEquals("detail", new java.io.NotActiveException("detail").getMessage());
        assertNull(new java.io.NotActiveException().getCause());
    }

    @Test
    void java_io_NotSerializableException() {
        assertNull(new java.io.NotSerializableException().getCause());
    }

    @Test
    void java_io_StreamCorruptedException() {
        assertEquals("detail", new java.io.StreamCorruptedException("detail").getMessage());
        assertNull(new java.io.StreamCorruptedException().getCause());
    }

    @Test
    void java_io_SyncFailedException() {
        assertEquals("detail", new java.io.SyncFailedException("detail").getMessage());
    }

    @Test
    void java_io_UTFDataFormatException() {
        assertEquals("detail", new java.io.UTFDataFormatException("detail").getMessage());
        assertNull(new java.io.UTFDataFormatException().getCause());
    }

    @Test
    void java_io_UnsupportedEncodingException() {
        assertEquals("detail", new java.io.UnsupportedEncodingException("detail").getMessage());
        assertNull(new java.io.UnsupportedEncodingException().getCause());
    }

    @Test
    void java_lang_AbstractMethodError() {
        assertEquals("detail", new java.lang.AbstractMethodError("detail").getMessage());
        assertNull(new java.lang.AbstractMethodError().getCause());
    }

    @Test
    void java_lang_ArrayIndexOutOfBoundsException() {
        assertEquals("detail", new java.lang.ArrayIndexOutOfBoundsException("detail").getMessage());
        assertNull(new java.lang.ArrayIndexOutOfBoundsException().getCause());
    }

    @Test
    void java_lang_ArrayStoreException() {
        assertEquals("detail", new java.lang.ArrayStoreException("detail").getMessage());
        assertNull(new java.lang.ArrayStoreException().getCause());
    }

    @Test
    void java_lang_BootstrapMethodError() {
        Throwable cause = new IllegalStateException("nested");
        assertEquals("detail", new java.lang.BootstrapMethodError("detail").getMessage());
        assertSame(cause, new java.lang.BootstrapMethodError(cause).getCause());
        assertNull(new java.lang.BootstrapMethodError().getCause());
    }

    @Test
    void java_lang_ClassCastException() {
        assertNull(new java.lang.ClassCastException().getCause());
    }

    @Test
    void java_lang_ClassCircularityError() {
        assertEquals("detail", new java.lang.ClassCircularityError("detail").getMessage());
        assertNull(new java.lang.ClassCircularityError().getCause());
    }

    @Test
    void java_lang_ClassNotFoundException() {
        assertNull(new java.lang.ClassNotFoundException().getCause());
    }

    @Test
    void java_lang_CloneNotSupportedException() {
        assertEquals("detail", new java.lang.CloneNotSupportedException("detail").getMessage());
        assertNull(new java.lang.CloneNotSupportedException().getCause());
    }

    @Test
    void java_lang_Error() {
        Throwable cause = new IllegalStateException("nested");
        var wrapped = new java.lang.Error("detail", cause);
        assertSame(cause, wrapped.getCause());
        assertEquals("detail", wrapped.getMessage());
    }

    @Test
    void java_lang_IllegalAccessError() {
        assertEquals("detail", new java.lang.IllegalAccessError("detail").getMessage());
        assertNull(new java.lang.IllegalAccessError().getCause());
    }

    @Test
    void java_lang_IllegalAccessException() {
        assertEquals("detail", new java.lang.IllegalAccessException("detail").getMessage());
        assertNull(new java.lang.IllegalAccessException().getCause());
    }

    @Test
    void java_lang_IllegalArgumentException() {
        Throwable cause = new IllegalStateException("nested");
        var wrapped = new java.lang.IllegalArgumentException("detail", cause);
        assertSame(cause, wrapped.getCause());
        assertEquals("detail", wrapped.getMessage());
        assertSame(cause, new java.lang.IllegalArgumentException(cause).getCause());
    }

    @Test
    void java_lang_IllegalCallerException() {
        assertEquals("detail", new java.lang.IllegalCallerException("detail").getMessage());
        assertNull(new java.lang.IllegalCallerException().getCause());
    }

    @Test
    void java_lang_IllegalMonitorStateException() {
        assertNull(new java.lang.IllegalMonitorStateException().getCause());
    }

    @Test
    void java_lang_IllegalThreadStateException() {
        assertEquals("detail", new java.lang.IllegalThreadStateException("detail").getMessage());
        assertNull(new java.lang.IllegalThreadStateException().getCause());
    }

    @Test
    void java_lang_IncompatibleClassChangeError() {
        assertEquals("detail", new java.lang.IncompatibleClassChangeError("detail").getMessage());
        assertNull(new java.lang.IncompatibleClassChangeError().getCause());
    }

    @Test
    void java_lang_InstantiationError() {
        assertEquals("detail", new java.lang.InstantiationError("detail").getMessage());
        assertNull(new java.lang.InstantiationError().getCause());
    }

    @Test
    void java_lang_InstantiationException() {
        assertEquals("detail", new java.lang.InstantiationException("detail").getMessage());
        assertNull(new java.lang.InstantiationException().getCause());
    }

    @Test
    void java_lang_InternalError() {
        Throwable cause = new IllegalStateException("nested");
        assertEquals("detail", new java.lang.InternalError("detail").getMessage());
        var wrapped = new java.lang.InternalError("detail", cause);
        assertSame(cause, wrapped.getCause());
        assertEquals("detail", wrapped.getMessage());
        assertSame(cause, new java.lang.InternalError(cause).getCause());
        assertNull(new java.lang.InternalError().getCause());
    }

    @Test
    void java_lang_LinkageError() {
        Throwable cause = new IllegalStateException("nested");
        var wrapped = new java.lang.LinkageError("detail", cause);
        assertSame(cause, wrapped.getCause());
        assertEquals("detail", wrapped.getMessage());
        assertNull(new java.lang.LinkageError().getCause());
    }

    @Test
    void java_lang_MatchException() {
        Throwable cause = new IllegalStateException("nested");
        var wrapped = new java.lang.MatchException("detail", cause);
        assertSame(cause, wrapped.getCause());
        assertEquals("detail", wrapped.getMessage());
    }

    @Test
    void java_lang_NegativeArraySizeException() {
        assertEquals("detail", new java.lang.NegativeArraySizeException("detail").getMessage());
        assertNull(new java.lang.NegativeArraySizeException().getCause());
    }

    @Test
    void java_lang_NoClassDefFoundError() {
        assertEquals("detail", new java.lang.NoClassDefFoundError("detail").getMessage());
        assertNull(new java.lang.NoClassDefFoundError().getCause());
    }

    @Test
    void java_lang_NoSuchFieldError() {
        assertEquals("detail", new java.lang.NoSuchFieldError("detail").getMessage());
        assertNull(new java.lang.NoSuchFieldError().getCause());
    }

    @Test
    void java_lang_NoSuchFieldException() {
        assertEquals("detail", new java.lang.NoSuchFieldException("detail").getMessage());
        assertNull(new java.lang.NoSuchFieldException().getCause());
    }

    @Test
    void java_lang_NoSuchMethodError() {
        assertEquals("detail", new java.lang.NoSuchMethodError("detail").getMessage());
    }

    @Test
    void java_lang_NoSuchMethodException() {
        assertNull(new java.lang.NoSuchMethodException().getCause());
    }

    @Test
    void java_lang_NumberFormatException() {
        assertNull(new java.lang.NumberFormatException().getCause());
    }

    @Test
    void java_lang_OutOfMemoryError() {
        assertEquals("detail", new java.lang.OutOfMemoryError("detail").getMessage());
        assertNull(new java.lang.OutOfMemoryError().getCause());
    }

    @Test
    void java_lang_ReflectiveOperationException() {
        Throwable cause = new IllegalStateException("nested");
        assertEquals("detail", new java.lang.ReflectiveOperationException("detail").getMessage());
        var wrapped = new java.lang.ReflectiveOperationException("detail", cause);
        assertSame(cause, wrapped.getCause());
        assertEquals("detail", wrapped.getMessage());
        assertSame(cause, new java.lang.ReflectiveOperationException(cause).getCause());
        assertNull(new java.lang.ReflectiveOperationException().getCause());
    }

    @Test
    void java_lang_RuntimeException() {
        Throwable cause = new IllegalStateException("nested");
        var wrapped = new java.lang.RuntimeException("detail", cause);
        assertSame(cause, wrapped.getCause());
        assertEquals("detail", wrapped.getMessage());
    }

    @Test
    void java_lang_StackOverflowError() {
        assertNull(new java.lang.StackOverflowError().getCause());
    }

    @Test
    void java_lang_StringIndexOutOfBoundsException() {
        assertEquals("detail", new java.lang.StringIndexOutOfBoundsException("detail").getMessage());
        assertNull(new java.lang.StringIndexOutOfBoundsException().getCause());
    }

    @Test
    void java_lang_ThreadDeath() {
        assertNull(new java.lang.ThreadDeath().getCause());
    }

    @Test
    void java_lang_Throwable() {
        Throwable cause = new IllegalStateException("nested");
        var wrapped = new java.lang.Throwable("detail", cause);
        assertSame(cause, wrapped.getCause());
        assertEquals("detail", wrapped.getMessage());
    }

    @Test
    void java_lang_UnsatisfiedLinkError() {
        assertEquals("detail", new java.lang.UnsatisfiedLinkError("detail").getMessage());
        assertNull(new java.lang.UnsatisfiedLinkError().getCause());
    }

    @Test
    void java_lang_UnsupportedClassVersionError() {
        assertNull(new java.lang.UnsupportedClassVersionError().getCause());
    }

    @Test
    void java_lang_UnsupportedOperationException() {
        Throwable cause = new IllegalStateException("nested");
        var wrapped = new java.lang.UnsupportedOperationException("detail", cause);
        assertSame(cause, wrapped.getCause());
        assertEquals("detail", wrapped.getMessage());
        assertSame(cause, new java.lang.UnsupportedOperationException(cause).getCause());
    }

    @Test
    void java_lang_VerifyError() {
        assertNull(new java.lang.VerifyError().getCause());
    }

    @Test
    void java_lang_WrongThreadException() {
        assertEquals("detail", new java.lang.WrongThreadException("detail").getMessage());
        assertNull(new java.lang.WrongThreadException().getCause());
    }

    @Test
    void java_lang_instrument_UnmodifiableClassException() {
        assertNull(new java.lang.instrument.UnmodifiableClassException().getCause());
    }

    @Test
    void java_lang_instrument_UnmodifiableModuleException() {
        assertEquals("detail", new java.lang.instrument.UnmodifiableModuleException("detail").getMessage());
        assertNull(new java.lang.instrument.UnmodifiableModuleException().getCause());
    }

    @Test
    void java_lang_invoke_WrongMethodTypeException() {
        assertEquals("detail", new java.lang.invoke.WrongMethodTypeException("detail").getMessage());
        assertNull(new java.lang.invoke.WrongMethodTypeException().getCause());
    }

    @Test
    void java_lang_module_FindException() {
        Throwable cause = new IllegalStateException("nested");
        var wrapped = new java.lang.module.FindException("detail", cause);
        assertSame(cause, wrapped.getCause());
        assertEquals("detail", wrapped.getMessage());
        assertSame(cause, new java.lang.module.FindException(cause).getCause());
        assertNull(new java.lang.module.FindException().getCause());
    }

    @Test
    void java_lang_module_InvalidModuleDescriptorException() {
        assertEquals("detail", new java.lang.module.InvalidModuleDescriptorException("detail").getMessage());
        assertNull(new java.lang.module.InvalidModuleDescriptorException().getCause());
    }

    @Test
    void java_lang_module_ResolutionException() {
        Throwable cause = new IllegalStateException("nested");
        assertEquals("detail", new java.lang.module.ResolutionException("detail").getMessage());
        assertSame(cause, new java.lang.module.ResolutionException(cause).getCause());
        assertNull(new java.lang.module.ResolutionException().getCause());
    }

    @Test
    void java_net_BindException() {
        assertEquals("detail", new java.net.BindException("detail").getMessage());
        assertNull(new java.net.BindException().getCause());
    }

    @Test
    void java_net_ConnectException() {
        assertNull(new java.net.ConnectException().getCause());
    }

    @Test
    void java_net_SocketException() {
        assertNull(new java.net.SocketException().getCause());
    }

    @Test
    void java_net_UnknownServiceException() {
        assertEquals("detail", new java.net.UnknownServiceException("detail").getMessage());
        assertNull(new java.net.UnknownServiceException().getCause());
    }

    @Test
    void java_nio_channels_AcceptPendingException() {
        assertNull(new java.nio.channels.AcceptPendingException().getCause());
    }

    @Test
    void java_nio_channels_AlreadyBoundException() {
        assertNull(new java.nio.channels.AlreadyBoundException().getCause());
    }

    @Test
    void java_nio_channels_AlreadyConnectedException() {
        assertNull(new java.nio.channels.AlreadyConnectedException().getCause());
    }

    @Test
    void java_nio_channels_AsynchronousCloseException() {
        assertNull(new java.nio.channels.AsynchronousCloseException().getCause());
    }

    @Test
    void java_nio_channels_CancelledKeyException() {
        assertNull(new java.nio.channels.CancelledKeyException().getCause());
    }

    @Test
    void java_nio_channels_ClosedSelectorException() {
        assertNull(new java.nio.channels.ClosedSelectorException().getCause());
    }

    @Test
    void java_nio_channels_ConnectionPendingException() {
        assertNull(new java.nio.channels.ConnectionPendingException().getCause());
    }

    @Test
    void java_nio_channels_FileLockInterruptionException() {
        assertNull(new java.nio.channels.FileLockInterruptionException().getCause());
    }

    @Test
    void java_nio_channels_IllegalBlockingModeException() {
        assertNull(new java.nio.channels.IllegalBlockingModeException().getCause());
    }

    @Test
    void java_nio_channels_IllegalChannelGroupException() {
        assertNull(new java.nio.channels.IllegalChannelGroupException().getCause());
    }

    @Test
    void java_nio_channels_IllegalSelectorException() {
        assertNull(new java.nio.channels.IllegalSelectorException().getCause());
    }

    @Test
    void java_nio_channels_InterruptedByTimeoutException() {
        assertNull(new java.nio.channels.InterruptedByTimeoutException().getCause());
    }

    @Test
    void java_nio_channels_NoConnectionPendingException() {
        assertNull(new java.nio.channels.NoConnectionPendingException().getCause());
    }

    @Test
    void java_nio_channels_NonReadableChannelException() {
        assertNull(new java.nio.channels.NonReadableChannelException().getCause());
    }

    @Test
    void java_nio_channels_NonWritableChannelException() {
        assertNull(new java.nio.channels.NonWritableChannelException().getCause());
    }

    @Test
    void java_nio_channels_NotYetBoundException() {
        assertNull(new java.nio.channels.NotYetBoundException().getCause());
    }

    @Test
    void java_nio_channels_NotYetConnectedException() {
        assertNull(new java.nio.channels.NotYetConnectedException().getCause());
    }

    @Test
    void java_nio_channels_OverlappingFileLockException() {
        assertNull(new java.nio.channels.OverlappingFileLockException().getCause());
    }

    @Test
    void java_nio_channels_ReadPendingException() {
        assertNull(new java.nio.channels.ReadPendingException().getCause());
    }

    @Test
    void java_nio_channels_ShutdownChannelGroupException() {
        assertNull(new java.nio.channels.ShutdownChannelGroupException().getCause());
    }

    @Test
    void java_nio_channels_UnresolvedAddressException() {
        assertNull(new java.nio.channels.UnresolvedAddressException().getCause());
    }

    @Test
    void java_nio_channels_UnsupportedAddressTypeException() {
        assertNull(new java.nio.channels.UnsupportedAddressTypeException().getCause());
    }

    @Test
    void java_nio_channels_WritePendingException() {
        assertNull(new java.nio.channels.WritePendingException().getCause());
    }

    @Test
    void java_security_DigestException() {
        Throwable cause = new IllegalStateException("nested");
        assertEquals("detail", new java.security.DigestException("detail").getMessage());
        var wrapped = new java.security.DigestException("detail", cause);
        assertSame(cause, wrapped.getCause());
        assertEquals("detail", wrapped.getMessage());
        assertNull(new java.security.DigestException().getCause());
    }

    @Test
    void java_security_GeneralSecurityException() {
        Throwable cause = new IllegalStateException("nested");
        assertEquals("detail", new java.security.GeneralSecurityException("detail").getMessage());
        var wrapped = new java.security.GeneralSecurityException("detail", cause);
        assertSame(cause, wrapped.getCause());
        assertEquals("detail", wrapped.getMessage());
        assertSame(cause, new java.security.GeneralSecurityException(cause).getCause());
        assertNull(new java.security.GeneralSecurityException().getCause());
    }

    @Test
    void java_security_InvalidAlgorithmParameterException() {
        Throwable cause = new IllegalStateException("nested");
        var wrapped = new java.security.InvalidAlgorithmParameterException("detail", cause);
        assertSame(cause, wrapped.getCause());
        assertEquals("detail", wrapped.getMessage());
        assertSame(cause, new java.security.InvalidAlgorithmParameterException(cause).getCause());
        assertNull(new java.security.InvalidAlgorithmParameterException().getCause());
    }

    @Test
    void java_security_InvalidKeyException() {
        Throwable cause = new IllegalStateException("nested");
        var wrapped = new java.security.InvalidKeyException("detail", cause);
        assertSame(cause, wrapped.getCause());
        assertEquals("detail", wrapped.getMessage());
    }

    @Test
    void java_security_KeyException() {
        Throwable cause = new IllegalStateException("nested");
        assertEquals("detail", new java.security.KeyException("detail").getMessage());
        assertSame(cause, new java.security.KeyException(cause).getCause());
        assertNull(new java.security.KeyException().getCause());
    }

    @Test
    void java_security_KeyStoreException() {
        Throwable cause = new IllegalStateException("nested");
        assertEquals("detail", new java.security.KeyStoreException("detail").getMessage());
        var wrapped = new java.security.KeyStoreException("detail", cause);
        assertSame(cause, wrapped.getCause());
        assertEquals("detail", wrapped.getMessage());
        assertNull(new java.security.KeyStoreException().getCause());
    }

    @Test
    void java_security_NoSuchAlgorithmException() {
        Throwable cause = new IllegalStateException("nested");
        var wrapped = new java.security.NoSuchAlgorithmException("detail", cause);
        assertSame(cause, wrapped.getCause());
        assertEquals("detail", wrapped.getMessage());
        assertNull(new java.security.NoSuchAlgorithmException().getCause());
    }

    @Test
    void java_security_NoSuchProviderException() {
        assertEquals("detail", new java.security.NoSuchProviderException("detail").getMessage());
        assertNull(new java.security.NoSuchProviderException().getCause());
    }

    @Test
    void java_security_ProviderException() {
        Throwable cause = new IllegalStateException("nested");
        assertEquals("detail", new java.security.ProviderException("detail").getMessage());
        var wrapped = new java.security.ProviderException("detail", cause);
        assertSame(cause, wrapped.getCause());
        assertEquals("detail", wrapped.getMessage());
        assertNull(new java.security.ProviderException().getCause());
    }

    @Test
    void java_security_SignatureException() {
        Throwable cause = new IllegalStateException("nested");
        assertEquals("detail", new java.security.SignatureException("detail").getMessage());
        assertSame(cause, new java.security.SignatureException(cause).getCause());
    }

    @Test
    void java_security_UnrecoverableEntryException() {
        assertEquals("detail", new java.security.UnrecoverableEntryException("detail").getMessage());
        assertNull(new java.security.UnrecoverableEntryException().getCause());
    }

    @Test
    void java_security_UnrecoverableKeyException() {
        assertEquals("detail", new java.security.UnrecoverableKeyException("detail").getMessage());
        assertNull(new java.security.UnrecoverableKeyException().getCause());
    }

    @Test
    void java_security_spec_InvalidKeySpecException() {
        Throwable cause = new IllegalStateException("nested");
        assertEquals("detail", new java.security.spec.InvalidKeySpecException("detail").getMessage());
        var wrapped = new java.security.spec.InvalidKeySpecException("detail", cause);
        assertSame(cause, wrapped.getCause());
        assertEquals("detail", wrapped.getMessage());
    }

    @Test
    void java_security_spec_InvalidParameterSpecException() {
        assertEquals("detail", new java.security.spec.InvalidParameterSpecException("detail").getMessage());
        assertNull(new java.security.spec.InvalidParameterSpecException().getCause());
    }

    @Test
    void java_sql_BatchUpdateException() {
        assertNull(new java.sql.BatchUpdateException().getCause());
    }

    @Test
    void java_sql_SQLClientInfoException() {
        assertNull(new java.sql.SQLClientInfoException().getCause());
    }

    @Test
    void java_sql_SQLDataException() {
        Throwable cause = new IllegalStateException("nested");
        var sql0 = new java.sql.SQLDataException("reason", "22000");
        assertEquals("reason", sql0.getMessage());
        assertEquals("22000", sql0.getSQLState());
        assertEquals(0, sql0.getErrorCode());
        var sql4 = new java.sql.SQLDataException("reason", "22000", 17);
        assertEquals("reason", sql4.getMessage());
        assertEquals("22000", sql4.getSQLState());
        assertEquals(17, sql4.getErrorCode());
        var sql8 = new java.sql.SQLDataException("reason", "22000", cause);
        assertEquals("reason", sql8.getMessage());
        assertEquals("22000", sql8.getSQLState());
        assertEquals(0, sql8.getErrorCode());
        assertSame(cause, sql8.getCause());
        assertEquals("detail", new java.sql.SQLDataException("detail").getMessage());
        var wrapped = new java.sql.SQLDataException("detail", cause);
        assertSame(cause, wrapped.getCause());
        assertEquals("detail", wrapped.getMessage());
        assertSame(cause, new java.sql.SQLDataException(cause).getCause());
        assertNull(new java.sql.SQLDataException().getCause());
    }

    @Test
    void java_sql_SQLFeatureNotSupportedException() {
        Throwable cause = new IllegalStateException("nested");
        var sql0 = new java.sql.SQLFeatureNotSupportedException("reason", "22000");
        assertEquals("reason", sql0.getMessage());
        assertEquals("22000", sql0.getSQLState());
        assertEquals(0, sql0.getErrorCode());
        var sql4 = new java.sql.SQLFeatureNotSupportedException("reason", "22000", 17);
        assertEquals("reason", sql4.getMessage());
        assertEquals("22000", sql4.getSQLState());
        assertEquals(17, sql4.getErrorCode());
        var sql8 = new java.sql.SQLFeatureNotSupportedException("reason", "22000", cause);
        assertEquals("reason", sql8.getMessage());
        assertEquals("22000", sql8.getSQLState());
        assertEquals(0, sql8.getErrorCode());
        assertSame(cause, sql8.getCause());
        var sql13 = new java.sql.SQLFeatureNotSupportedException("reason", "22000", 17, cause);
        assertEquals("reason", sql13.getMessage());
        assertEquals("22000", sql13.getSQLState());
        assertEquals(17, sql13.getErrorCode());
        assertSame(cause, sql13.getCause());
        assertEquals("detail", new java.sql.SQLFeatureNotSupportedException("detail").getMessage());
        var wrapped = new java.sql.SQLFeatureNotSupportedException("detail", cause);
        assertSame(cause, wrapped.getCause());
        assertEquals("detail", wrapped.getMessage());
        assertSame(cause, new java.sql.SQLFeatureNotSupportedException(cause).getCause());
    }

    @Test
    void java_sql_SQLIntegrityConstraintViolationException() {
        Throwable cause = new IllegalStateException("nested");
        var sql0 = new java.sql.SQLIntegrityConstraintViolationException("reason", "22000", 17);
        assertEquals("reason", sql0.getMessage());
        assertEquals("22000", sql0.getSQLState());
        assertEquals(17, sql0.getErrorCode());
        var sql4 = new java.sql.SQLIntegrityConstraintViolationException("reason", "22000", cause);
        assertEquals("reason", sql4.getMessage());
        assertEquals("22000", sql4.getSQLState());
        assertEquals(0, sql4.getErrorCode());
        assertSame(cause, sql4.getCause());
        var sql9 = new java.sql.SQLIntegrityConstraintViolationException("reason", "22000", 17, cause);
        assertEquals("reason", sql9.getMessage());
        assertEquals("22000", sql9.getSQLState());
        assertEquals(17, sql9.getErrorCode());
        assertSame(cause, sql9.getCause());
        var wrapped = new java.sql.SQLIntegrityConstraintViolationException("detail", cause);
        assertSame(cause, wrapped.getCause());
        assertEquals("detail", wrapped.getMessage());
        assertSame(cause, new java.sql.SQLIntegrityConstraintViolationException(cause).getCause());
        assertNull(new java.sql.SQLIntegrityConstraintViolationException().getCause());
    }

    @Test
    void java_sql_SQLInvalidAuthorizationSpecException() {
        Throwable cause = new IllegalStateException("nested");
        var sql0 = new java.sql.SQLInvalidAuthorizationSpecException("reason", "22000");
        assertEquals("reason", sql0.getMessage());
        assertEquals("22000", sql0.getSQLState());
        assertEquals(0, sql0.getErrorCode());
        var sql4 = new java.sql.SQLInvalidAuthorizationSpecException("reason", "22000", 17);
        assertEquals("reason", sql4.getMessage());
        assertEquals("22000", sql4.getSQLState());
        assertEquals(17, sql4.getErrorCode());
        var sql8 = new java.sql.SQLInvalidAuthorizationSpecException("reason", "22000", cause);
        assertEquals("reason", sql8.getMessage());
        assertEquals("22000", sql8.getSQLState());
        assertEquals(0, sql8.getErrorCode());
        assertSame(cause, sql8.getCause());
        var sql13 = new java.sql.SQLInvalidAuthorizationSpecException("reason", "22000", 17, cause);
        assertEquals("reason", sql13.getMessage());
        assertEquals("22000", sql13.getSQLState());
        assertEquals(17, sql13.getErrorCode());
        assertSame(cause, sql13.getCause());
        assertEquals("detail", new java.sql.SQLInvalidAuthorizationSpecException("detail").getMessage());
        var wrapped = new java.sql.SQLInvalidAuthorizationSpecException("detail", cause);
        assertSame(cause, wrapped.getCause());
        assertEquals("detail", wrapped.getMessage());
        assertSame(cause, new java.sql.SQLInvalidAuthorizationSpecException(cause).getCause());
        assertNull(new java.sql.SQLInvalidAuthorizationSpecException().getCause());
    }

    @Test
    void java_sql_SQLNonTransientConnectionException() {
        Throwable cause = new IllegalStateException("nested");
        var sql0 = new java.sql.SQLNonTransientConnectionException("reason", "22000");
        assertEquals("reason", sql0.getMessage());
        assertEquals("22000", sql0.getSQLState());
        assertEquals(0, sql0.getErrorCode());
        var sql4 = new java.sql.SQLNonTransientConnectionException("reason", "22000", 17);
        assertEquals("reason", sql4.getMessage());
        assertEquals("22000", sql4.getSQLState());
        assertEquals(17, sql4.getErrorCode());
        var sql8 = new java.sql.SQLNonTransientConnectionException("reason", "22000", cause);
        assertEquals("reason", sql8.getMessage());
        assertEquals("22000", sql8.getSQLState());
        assertEquals(0, sql8.getErrorCode());
        assertSame(cause, sql8.getCause());
        var sql13 = new java.sql.SQLNonTransientConnectionException("reason", "22000", 17, cause);
        assertEquals("reason", sql13.getMessage());
        assertEquals("22000", sql13.getSQLState());
        assertEquals(17, sql13.getErrorCode());
        assertSame(cause, sql13.getCause());
        assertEquals("detail", new java.sql.SQLNonTransientConnectionException("detail").getMessage());
        var wrapped = new java.sql.SQLNonTransientConnectionException("detail", cause);
        assertSame(cause, wrapped.getCause());
        assertEquals("detail", wrapped.getMessage());
        assertSame(cause, new java.sql.SQLNonTransientConnectionException(cause).getCause());
        assertNull(new java.sql.SQLNonTransientConnectionException().getCause());
    }

    @Test
    void java_sql_SQLNonTransientException() {
        Throwable cause = new IllegalStateException("nested");
        var sql0 = new java.sql.SQLNonTransientException("reason", "22000");
        assertEquals("reason", sql0.getMessage());
        assertEquals("22000", sql0.getSQLState());
        assertEquals(0, sql0.getErrorCode());
        var sql4 = new java.sql.SQLNonTransientException("reason", "22000", 17);
        assertEquals("reason", sql4.getMessage());
        assertEquals("22000", sql4.getSQLState());
        assertEquals(17, sql4.getErrorCode());
        var sql8 = new java.sql.SQLNonTransientException("reason", "22000", cause);
        assertEquals("reason", sql8.getMessage());
        assertEquals("22000", sql8.getSQLState());
        assertEquals(0, sql8.getErrorCode());
        assertSame(cause, sql8.getCause());
        var sql13 = new java.sql.SQLNonTransientException("reason", "22000", 17, cause);
        assertEquals("reason", sql13.getMessage());
        assertEquals("22000", sql13.getSQLState());
        assertEquals(17, sql13.getErrorCode());
        assertSame(cause, sql13.getCause());
        assertEquals("detail", new java.sql.SQLNonTransientException("detail").getMessage());
        var wrapped = new java.sql.SQLNonTransientException("detail", cause);
        assertSame(cause, wrapped.getCause());
        assertEquals("detail", wrapped.getMessage());
        assertSame(cause, new java.sql.SQLNonTransientException(cause).getCause());
        assertNull(new java.sql.SQLNonTransientException().getCause());
    }

    @Test
    void java_sql_SQLRecoverableException() {
        Throwable cause = new IllegalStateException("nested");
        var sql0 = new java.sql.SQLRecoverableException("reason", "22000");
        assertEquals("reason", sql0.getMessage());
        assertEquals("22000", sql0.getSQLState());
        assertEquals(0, sql0.getErrorCode());
        var sql4 = new java.sql.SQLRecoverableException("reason", "22000", 17);
        assertEquals("reason", sql4.getMessage());
        assertEquals("22000", sql4.getSQLState());
        assertEquals(17, sql4.getErrorCode());
        var sql8 = new java.sql.SQLRecoverableException("reason", "22000", cause);
        assertEquals("reason", sql8.getMessage());
        assertEquals("22000", sql8.getSQLState());
        assertEquals(0, sql8.getErrorCode());
        assertSame(cause, sql8.getCause());
        var sql13 = new java.sql.SQLRecoverableException("reason", "22000", 17, cause);
        assertEquals("reason", sql13.getMessage());
        assertEquals("22000", sql13.getSQLState());
        assertEquals(17, sql13.getErrorCode());
        assertSame(cause, sql13.getCause());
        assertEquals("detail", new java.sql.SQLRecoverableException("detail").getMessage());
        var wrapped = new java.sql.SQLRecoverableException("detail", cause);
        assertSame(cause, wrapped.getCause());
        assertEquals("detail", wrapped.getMessage());
        assertNull(new java.sql.SQLRecoverableException().getCause());
    }

    @Test
    void java_sql_SQLSyntaxErrorException() {
        Throwable cause = new IllegalStateException("nested");
        var sql0 = new java.sql.SQLSyntaxErrorException("reason", "22000");
        assertEquals("reason", sql0.getMessage());
        assertEquals("22000", sql0.getSQLState());
        assertEquals(0, sql0.getErrorCode());
        var sql4 = new java.sql.SQLSyntaxErrorException("reason", "22000", 17);
        assertEquals("reason", sql4.getMessage());
        assertEquals("22000", sql4.getSQLState());
        assertEquals(17, sql4.getErrorCode());
        var sql8 = new java.sql.SQLSyntaxErrorException("reason", "22000", cause);
        assertEquals("reason", sql8.getMessage());
        assertEquals("22000", sql8.getSQLState());
        assertEquals(0, sql8.getErrorCode());
        assertSame(cause, sql8.getCause());
        var sql13 = new java.sql.SQLSyntaxErrorException("reason", "22000", 17, cause);
        assertEquals("reason", sql13.getMessage());
        assertEquals("22000", sql13.getSQLState());
        assertEquals(17, sql13.getErrorCode());
        assertSame(cause, sql13.getCause());
        assertEquals("detail", new java.sql.SQLSyntaxErrorException("detail").getMessage());
        var wrapped = new java.sql.SQLSyntaxErrorException("detail", cause);
        assertSame(cause, wrapped.getCause());
        assertEquals("detail", wrapped.getMessage());
        assertSame(cause, new java.sql.SQLSyntaxErrorException(cause).getCause());
        assertNull(new java.sql.SQLSyntaxErrorException().getCause());
    }

    @Test
    void java_sql_SQLTimeoutException() {
        Throwable cause = new IllegalStateException("nested");
        var sql0 = new java.sql.SQLTimeoutException("reason", "22000");
        assertEquals("reason", sql0.getMessage());
        assertEquals("22000", sql0.getSQLState());
        assertEquals(0, sql0.getErrorCode());
        var sql4 = new java.sql.SQLTimeoutException("reason", "22000", 17);
        assertEquals("reason", sql4.getMessage());
        assertEquals("22000", sql4.getSQLState());
        assertEquals(17, sql4.getErrorCode());
        var sql8 = new java.sql.SQLTimeoutException("reason", "22000", cause);
        assertEquals("reason", sql8.getMessage());
        assertEquals("22000", sql8.getSQLState());
        assertEquals(0, sql8.getErrorCode());
        assertSame(cause, sql8.getCause());
        assertEquals("detail", new java.sql.SQLTimeoutException("detail").getMessage());
        var wrapped = new java.sql.SQLTimeoutException("detail", cause);
        assertSame(cause, wrapped.getCause());
        assertEquals("detail", wrapped.getMessage());
        assertSame(cause, new java.sql.SQLTimeoutException(cause).getCause());
        assertNull(new java.sql.SQLTimeoutException().getCause());
    }

    @Test
    void java_sql_SQLTransactionRollbackException() {
        Throwable cause = new IllegalStateException("nested");
        var sql0 = new java.sql.SQLTransactionRollbackException("reason", "22000");
        assertEquals("reason", sql0.getMessage());
        assertEquals("22000", sql0.getSQLState());
        assertEquals(0, sql0.getErrorCode());
        var sql4 = new java.sql.SQLTransactionRollbackException("reason", "22000", 17);
        assertEquals("reason", sql4.getMessage());
        assertEquals("22000", sql4.getSQLState());
        assertEquals(17, sql4.getErrorCode());
        var sql8 = new java.sql.SQLTransactionRollbackException("reason", "22000", cause);
        assertEquals("reason", sql8.getMessage());
        assertEquals("22000", sql8.getSQLState());
        assertEquals(0, sql8.getErrorCode());
        assertSame(cause, sql8.getCause());
        var sql13 = new java.sql.SQLTransactionRollbackException("reason", "22000", 17, cause);
        assertEquals("reason", sql13.getMessage());
        assertEquals("22000", sql13.getSQLState());
        assertEquals(17, sql13.getErrorCode());
        assertSame(cause, sql13.getCause());
        assertEquals("detail", new java.sql.SQLTransactionRollbackException("detail").getMessage());
        var wrapped = new java.sql.SQLTransactionRollbackException("detail", cause);
        assertSame(cause, wrapped.getCause());
        assertEquals("detail", wrapped.getMessage());
        assertSame(cause, new java.sql.SQLTransactionRollbackException(cause).getCause());
        assertNull(new java.sql.SQLTransactionRollbackException().getCause());
    }

    @Test
    void java_sql_SQLTransientConnectionException() {
        Throwable cause = new IllegalStateException("nested");
        var sql0 = new java.sql.SQLTransientConnectionException("reason", "22000");
        assertEquals("reason", sql0.getMessage());
        assertEquals("22000", sql0.getSQLState());
        assertEquals(0, sql0.getErrorCode());
        var sql4 = new java.sql.SQLTransientConnectionException("reason", "22000", 17);
        assertEquals("reason", sql4.getMessage());
        assertEquals("22000", sql4.getSQLState());
        assertEquals(17, sql4.getErrorCode());
        var sql8 = new java.sql.SQLTransientConnectionException("reason", "22000", cause);
        assertEquals("reason", sql8.getMessage());
        assertEquals("22000", sql8.getSQLState());
        assertEquals(0, sql8.getErrorCode());
        assertSame(cause, sql8.getCause());
        var sql13 = new java.sql.SQLTransientConnectionException("reason", "22000", 17, cause);
        assertEquals("reason", sql13.getMessage());
        assertEquals("22000", sql13.getSQLState());
        assertEquals(17, sql13.getErrorCode());
        assertSame(cause, sql13.getCause());
        assertEquals("detail", new java.sql.SQLTransientConnectionException("detail").getMessage());
        var wrapped = new java.sql.SQLTransientConnectionException("detail", cause);
        assertSame(cause, wrapped.getCause());
        assertEquals("detail", wrapped.getMessage());
        assertSame(cause, new java.sql.SQLTransientConnectionException(cause).getCause());
        assertNull(new java.sql.SQLTransientConnectionException().getCause());
    }

    @Test
    void java_sql_SQLTransientException() {
        Throwable cause = new IllegalStateException("nested");
        var sql0 = new java.sql.SQLTransientException("reason", "22000");
        assertEquals("reason", sql0.getMessage());
        assertEquals("22000", sql0.getSQLState());
        assertEquals(0, sql0.getErrorCode());
        var sql4 = new java.sql.SQLTransientException("reason", "22000", 17);
        assertEquals("reason", sql4.getMessage());
        assertEquals("22000", sql4.getSQLState());
        assertEquals(17, sql4.getErrorCode());
        var sql8 = new java.sql.SQLTransientException("reason", "22000", cause);
        assertEquals("reason", sql8.getMessage());
        assertEquals("22000", sql8.getSQLState());
        assertEquals(0, sql8.getErrorCode());
        assertSame(cause, sql8.getCause());
        var sql13 = new java.sql.SQLTransientException("reason", "22000", 17, cause);
        assertEquals("reason", sql13.getMessage());
        assertEquals("22000", sql13.getSQLState());
        assertEquals(17, sql13.getErrorCode());
        assertSame(cause, sql13.getCause());
        assertEquals("detail", new java.sql.SQLTransientException("detail").getMessage());
        var wrapped = new java.sql.SQLTransientException("detail", cause);
        assertSame(cause, wrapped.getCause());
        assertEquals("detail", wrapped.getMessage());
        assertSame(cause, new java.sql.SQLTransientException(cause).getCause());
        assertNull(new java.sql.SQLTransientException().getCause());
    }

    @Test
    void java_sql_SQLWarning() {
        Throwable cause = new IllegalStateException("nested");
        var sql0 = new java.sql.SQLWarning("reason", "22000", cause);
        assertEquals("reason", sql0.getMessage());
        assertEquals("22000", sql0.getSQLState());
        assertEquals(0, sql0.getErrorCode());
        assertSame(cause, sql0.getCause());
        var sql5 = new java.sql.SQLWarning("reason", "22000", 17, cause);
        assertEquals("reason", sql5.getMessage());
        assertEquals("22000", sql5.getSQLState());
        assertEquals(17, sql5.getErrorCode());
        assertSame(cause, sql5.getCause());
        assertEquals("detail", new java.sql.SQLWarning("detail").getMessage());
        var wrapped = new java.sql.SQLWarning("detail", cause);
        assertSame(cause, wrapped.getCause());
        assertEquals("detail", wrapped.getMessage());
        assertSame(cause, new java.sql.SQLWarning(cause).getCause());
        assertNull(new java.sql.SQLWarning().getCause());
    }

    @Test
    void java_time_DateTimeException() {
        Throwable cause = new IllegalStateException("nested");
        var wrapped = new java.time.DateTimeException("detail", cause);
        assertSame(cause, wrapped.getCause());
        assertEquals("detail", wrapped.getMessage());
    }

    @Test
    void java_time_zone_ZoneRulesException() {
        assertEquals("detail", new java.time.zone.ZoneRulesException("detail").getMessage());
    }

    @Test
    void java_util_ConcurrentModificationException() {
        assertEquals("detail", new java.util.ConcurrentModificationException("detail").getMessage());
    }

    @Test
    void java_util_InputMismatchException() {
        assertEquals("detail", new java.util.InputMismatchException("detail").getMessage());
    }

    @Test
    void java_util_NoSuchElementException() {
        assertEquals("detail", new java.util.NoSuchElementException("detail").getMessage());
    }

    @Test
    void java_util_TooManyListenersException() {
        assertEquals("detail", new java.util.TooManyListenersException("detail").getMessage());
    }

    @Test
    void java_util_concurrent_BrokenBarrierException() {
        assertNull(new java.util.concurrent.BrokenBarrierException().getCause());
    }

    @Test
    void java_util_concurrent_CancellationException() {
        assertEquals("detail", new java.util.concurrent.CancellationException("detail").getMessage());
        assertNull(new java.util.concurrent.CancellationException().getCause());
    }

    @Test
    void java_util_concurrent_RejectedExecutionException() {
        Throwable cause = new IllegalStateException("nested");
        var wrapped = new java.util.concurrent.RejectedExecutionException("detail", cause);
        assertSame(cause, wrapped.getCause());
        assertEquals("detail", wrapped.getMessage());
        assertSame(cause, new java.util.concurrent.RejectedExecutionException(cause).getCause());
    }

    @Test
    void java_util_concurrent_TimeoutException() {
        assertEquals("detail", new java.util.concurrent.TimeoutException("detail").getMessage());
        assertNull(new java.util.concurrent.TimeoutException().getCause());
    }

    @Test
    void java_util_prefs_BackingStoreException() {
        Throwable cause = new IllegalStateException("nested");
        assertSame(cause, new java.util.prefs.BackingStoreException(cause).getCause());
    }

    @Test
    void java_util_prefs_InvalidPreferencesFormatException() {
        Throwable cause = new IllegalStateException("nested");
        assertEquals("detail", new java.util.prefs.InvalidPreferencesFormatException("detail").getMessage());
        assertSame(cause, new java.util.prefs.InvalidPreferencesFormatException(cause).getCause());
    }

    @Test
    void java_util_zip_DataFormatException() {
        assertEquals("detail", new java.util.zip.DataFormatException("detail").getMessage());
    }

    @Test
    void java_util_zip_ZipException() {
        assertEquals("detail", new java.util.zip.ZipException("detail").getMessage());
    }
}
