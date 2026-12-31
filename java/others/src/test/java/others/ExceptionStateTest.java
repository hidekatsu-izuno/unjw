// SPDX-License-Identifier: Apache-2.0

package others;

import java.util.*;

import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

@SuppressWarnings({"unchecked", "rawtypes", "deprecation", "removal"})
class ExceptionStateTest {

    @Test
    void checkUncheckedIOException() throws Exception {
        assertEquals("detail", new java.io.UncheckedIOException("detail", new java.io.IOException("inner")).getMessage());
        assertEquals("inner", new java.io.UncheckedIOException("detail", new java.io.IOException("inner")).getCause().getMessage());
    }

    @Test
    void checkArrayIndexOutOfBoundsException() throws Exception {
        assertEquals("Array index out of range: 1", new java.lang.ArrayIndexOutOfBoundsException(1).getMessage());
    }

    @Test
    void checkAssertionError() throws Exception {
        assertEquals("A", new java.lang.AssertionError('A').getMessage());
        assertEquals("2.5", new java.lang.AssertionError(2.5f).getMessage());
        assertEquals("2.5", new java.lang.AssertionError(2.5d).getMessage());
    }

    @Test
    void checkExceptionInInitializerError() throws Exception {
        assertNull(new java.lang.ExceptionInInitializerError().getMessage());
        assertEquals("detail", new java.lang.ExceptionInInitializerError("detail").getMessage());
    }

    @Test
    void checkIndexOutOfBoundsException() throws Exception {
        assertEquals("Index out of range: 1", new java.lang.IndexOutOfBoundsException(1).getMessage());
        assertEquals("Index out of range: 2", new java.lang.IndexOutOfBoundsException(2L).getMessage());
    }

    @Test
    void checkStringIndexOutOfBoundsException() throws Exception {
        assertEquals("String index out of range: 1", new java.lang.StringIndexOutOfBoundsException(1).getMessage());
    }

    @Test
    void checkAnnotationTypeMismatchException() throws Exception {
        assertEquals("Incorrectly typed data found for annotation element public int java.lang.String.length() (Found data of type detail)", new java.lang.annotation.AnnotationTypeMismatchException(String.class.getMethod("length"), "detail").getMessage());
    }

    @Test
    void checkStringConcatException() throws Exception {
        assertEquals("detail", new java.lang.invoke.StringConcatException("detail").getMessage());
    }

    @Test
    void checkGenericSignatureFormatError() throws Exception {
        assertNull(new java.lang.reflect.GenericSignatureFormatError().getMessage());
        assertEquals("detail", new java.lang.reflect.GenericSignatureFormatError("detail").getMessage());
    }

    @Test
    void checkInaccessibleObjectException() throws Exception {
        assertNull(new java.lang.reflect.InaccessibleObjectException().getMessage());
        assertEquals("detail", new java.lang.reflect.InaccessibleObjectException("detail").getMessage());
    }

    @Test
    void checkInvocationTargetException() throws Exception {
        assertEquals("detail", new java.lang.reflect.InvocationTargetException(new IllegalStateException("inner"), "detail").getMessage());
        assertEquals("inner", new java.lang.reflect.InvocationTargetException(new IllegalStateException("inner"), "detail").getCause().getMessage());
    }

    @Test
    void checkMalformedParameterizedTypeException() throws Exception {
        assertNull(new java.lang.reflect.MalformedParameterizedTypeException().getMessage());
        assertEquals("detail", new java.lang.reflect.MalformedParameterizedTypeException("detail").getMessage());
    }

    @Test
    void checkMalformedParametersException() throws Exception {
        assertNull(new java.lang.reflect.MalformedParametersException().getMessage());
        assertEquals("detail", new java.lang.reflect.MalformedParametersException("detail").getMessage());
    }

    @Test
    void checkUndeclaredThrowableException() throws Exception {
        assertEquals("detail", new java.lang.reflect.UndeclaredThrowableException(new IllegalStateException("inner"), "detail").getMessage());
        assertEquals("inner", new java.lang.reflect.UndeclaredThrowableException(new IllegalStateException("inner"), "detail").getCause().getMessage());
    }

    @Test
    void checkProtocolException() throws Exception {
        assertNull(new java.net.ProtocolException().getMessage());
    }

    @Test
    void checkURISyntaxException() throws Exception {
        assertEquals("detail at index 1: detail", new java.net.URISyntaxException("detail", "detail", 1).getMessage());
    }

    @Test
    void checkBufferUnderflowException() throws Exception {
        assertNull(new java.nio.BufferUnderflowException().getMessage());
    }

    @Test
    void checkInvalidMarkException() throws Exception {
        assertNull(new java.nio.InvalidMarkException().getMessage());
    }

    @Test
    void checkReadOnlyBufferException() throws Exception {
        assertNull(new java.nio.ReadOnlyBufferException().getMessage());
    }

    @Test
    void checkCharacterCodingException() throws Exception {
        assertNull(new java.nio.charset.CharacterCodingException().getMessage());
    }

    @Test
    void checkCoderMalfunctionError() throws Exception {
        assertEquals("java.lang.Exception: inner", new java.nio.charset.CoderMalfunctionError(new Exception("inner")).getMessage());
        assertEquals("inner", new java.nio.charset.CoderMalfunctionError(new Exception("inner")).getCause().getMessage());
    }

    @Test
    void checkMalformedInputException() throws Exception {
        assertEquals("Input length = 1", new java.nio.charset.MalformedInputException(1).getMessage());
    }

    @Test
    void checkUnmappableCharacterException() throws Exception {
        assertEquals("Input length = 1", new java.nio.charset.UnmappableCharacterException(1).getMessage());
    }

    @Test
    void checkAccessDeniedException() throws Exception {
        assertEquals("detail -> detail: detail", new java.nio.file.AccessDeniedException("detail", "detail", "detail").getMessage());
        assertEquals("detail", new java.nio.file.AccessDeniedException("detail", "detail", "detail").getFile());
    }

    @Test
    void checkClosedFileSystemException() throws Exception {
        assertNull(new java.nio.file.ClosedFileSystemException().getMessage());
    }

    @Test
    void checkClosedWatchServiceException() throws Exception {
        assertNull(new java.nio.file.ClosedWatchServiceException().getMessage());
    }

    @Test
    void checkDirectoryIteratorException() throws Exception {
        assertEquals("java.io.IOException: inner", new java.nio.file.DirectoryIteratorException(new java.io.IOException("inner")).getMessage());
        assertEquals("inner", new java.nio.file.DirectoryIteratorException(new java.io.IOException("inner")).getCause().getMessage());
    }

    @Test
    void checkDirectoryNotEmptyException() throws Exception {
        assertEquals("detail", new java.nio.file.DirectoryNotEmptyException("detail").getMessage());
        assertEquals("detail", new java.nio.file.DirectoryNotEmptyException("detail").getFile());
    }

    @Test
    void checkFileAlreadyExistsException() throws Exception {
        assertEquals("detail", new java.nio.file.FileAlreadyExistsException("detail").getMessage());
        assertEquals("detail", new java.nio.file.FileAlreadyExistsException("detail").getFile());
        assertEquals("detail -> detail: detail", new java.nio.file.FileAlreadyExistsException("detail", "detail", "detail").getMessage());
        assertEquals("detail", new java.nio.file.FileAlreadyExistsException("detail", "detail", "detail").getFile());
    }

    @Test
    void checkFileSystemAlreadyExistsException() throws Exception {
        assertNull(new java.nio.file.FileSystemAlreadyExistsException().getMessage());
        assertEquals("detail", new java.nio.file.FileSystemAlreadyExistsException("detail").getMessage());
    }

    @Test
    void checkFileSystemException() throws Exception {
        assertEquals("detail", new java.nio.file.FileSystemException("detail").getMessage());
    }

    @Test
    void checkFileSystemLoopException() throws Exception {
        assertEquals("detail", new java.nio.file.FileSystemLoopException("detail").getMessage());
    }

    @Test
    void checkFileSystemNotFoundException() throws Exception {
        assertNull(new java.nio.file.FileSystemNotFoundException().getMessage());
        assertEquals("detail", new java.nio.file.FileSystemNotFoundException("detail").getMessage());
    }

    @Test
    void checkInvalidPathException() throws Exception {
        assertEquals("detail: detail", new java.nio.file.InvalidPathException("detail", "detail").getMessage());
    }

    @Test
    void checkNoSuchFileException() throws Exception {
        assertEquals("detail -> detail: detail", new java.nio.file.NoSuchFileException("detail", "detail", "detail").getMessage());
        assertEquals("detail", new java.nio.file.NoSuchFileException("detail", "detail", "detail").getFile());
    }

    @Test
    void checkNotDirectoryException() throws Exception {
        assertEquals("detail", new java.nio.file.NotDirectoryException("detail").getMessage());
        assertEquals("detail", new java.nio.file.NotDirectoryException("detail").getFile());
    }

    @Test
    void checkNotLinkException() throws Exception {
        assertEquals("detail", new java.nio.file.NotLinkException("detail").getMessage());
        assertEquals("detail", new java.nio.file.NotLinkException("detail").getFile());
        assertEquals("detail -> detail: detail", new java.nio.file.NotLinkException("detail", "detail", "detail").getMessage());
        assertEquals("detail", new java.nio.file.NotLinkException("detail", "detail", "detail").getFile());
    }

    @Test
    void checkProviderMismatchException() throws Exception {
        assertNull(new java.nio.file.ProviderMismatchException().getMessage());
        assertEquals("detail", new java.nio.file.ProviderMismatchException("detail").getMessage());
    }

    @Test
    void checkProviderNotFoundException() throws Exception {
        assertNull(new java.nio.file.ProviderNotFoundException().getMessage());
        assertEquals("detail", new java.nio.file.ProviderNotFoundException("detail").getMessage());
    }

    @Test
    void checkReadOnlyFileSystemException() throws Exception {
        assertNull(new java.nio.file.ReadOnlyFileSystemException().getMessage());
    }

    @Test
    void checkAccessControlException() throws Exception {
        assertEquals("detail", new java.security.AccessControlException("detail").getMessage());
    }

    @Test
    void checkInvalidParameterException() throws Exception {
        assertNull(new java.security.InvalidParameterException().getMessage());
        assertEquals("detail", new java.security.InvalidParameterException("detail").getMessage());
        assertEquals("detail", new java.security.InvalidParameterException("detail", new IllegalStateException("inner")).getMessage());
        assertEquals("inner", new java.security.InvalidParameterException("detail", new IllegalStateException("inner")).getCause().getMessage());
    }

    @Test
    void checkCRLException() throws Exception {
        assertNull(new java.security.cert.CRLException().getMessage());
        assertEquals("detail", new java.security.cert.CRLException("detail").getMessage());
        assertEquals("detail", new java.security.cert.CRLException("detail", new IllegalStateException("inner")).getMessage());
        assertEquals("inner", new java.security.cert.CRLException("detail", new IllegalStateException("inner")).getCause().getMessage());
    }

    @Test
    void checkCertPathBuilderException() throws Exception {
        assertNull(new java.security.cert.CertPathBuilderException().getMessage());
        assertEquals("detail", new java.security.cert.CertPathBuilderException("detail").getMessage());
        assertEquals("detail", new java.security.cert.CertPathBuilderException("detail", new IllegalStateException("inner")).getMessage());
        assertEquals("inner", new java.security.cert.CertPathBuilderException("detail", new IllegalStateException("inner")).getCause().getMessage());
    }

    @Test
    void checkCertPathValidatorException() throws Exception {
        assertNull(new java.security.cert.CertPathValidatorException().getMessage());
        assertEquals("java.lang.IllegalStateException: inner", new java.security.cert.CertPathValidatorException(new IllegalStateException("inner")).getMessage());
        assertEquals("inner", new java.security.cert.CertPathValidatorException(new IllegalStateException("inner")).getCause().getMessage());
        assertEquals("detail", new java.security.cert.CertPathValidatorException("detail", new IllegalStateException("inner")).getMessage());
        assertEquals("inner", new java.security.cert.CertPathValidatorException("detail", new IllegalStateException("inner")).getCause().getMessage());
        assertEquals("detail", new java.security.cert.CertPathValidatorException("detail", new IllegalStateException("inner"), null, -1).getMessage());
        assertEquals("inner", new java.security.cert.CertPathValidatorException("detail", new IllegalStateException("inner"), null, -1).getCause().getMessage());
        assertEquals("detail", new java.security.cert.CertPathValidatorException("detail", new IllegalStateException("inner"), null, -1, java.security.cert.CertPathValidatorException.BasicReason.EXPIRED).getMessage());
        assertEquals("inner", new java.security.cert.CertPathValidatorException("detail", new IllegalStateException("inner"), null, -1, java.security.cert.CertPathValidatorException.BasicReason.EXPIRED).getCause().getMessage());
    }

    @Test
    void checkCertStoreException() throws Exception {
        assertNull(new java.security.cert.CertStoreException().getMessage());
        assertEquals("java.lang.IllegalStateException: inner", new java.security.cert.CertStoreException(new IllegalStateException("inner")).getMessage());
        assertEquals("inner", new java.security.cert.CertStoreException(new IllegalStateException("inner")).getCause().getMessage());
        assertEquals("detail", new java.security.cert.CertStoreException("detail", new IllegalStateException("inner")).getMessage());
        assertEquals("inner", new java.security.cert.CertStoreException("detail", new IllegalStateException("inner")).getCause().getMessage());
    }

    @Test
    void checkCertificateEncodingException() throws Exception {
        assertNull(new java.security.cert.CertificateEncodingException().getMessage());
        assertEquals("detail", new java.security.cert.CertificateEncodingException("detail", new IllegalStateException("inner")).getMessage());
        assertEquals("inner", new java.security.cert.CertificateEncodingException("detail", new IllegalStateException("inner")).getCause().getMessage());
    }

    @Test
    void checkCertificateException() throws Exception {
        assertNull(new java.security.cert.CertificateException().getMessage());
        assertEquals("detail", new java.security.cert.CertificateException("detail", new IllegalStateException("inner")).getMessage());
        assertEquals("inner", new java.security.cert.CertificateException("detail", new IllegalStateException("inner")).getCause().getMessage());
        assertEquals("java.lang.IllegalStateException: inner", new java.security.cert.CertificateException(new IllegalStateException("inner")).getMessage());
        assertEquals("inner", new java.security.cert.CertificateException(new IllegalStateException("inner")).getCause().getMessage());
    }

    @Test
    void checkCertificateExpiredException() throws Exception {
        assertNull(new java.security.cert.CertificateExpiredException().getMessage());
        assertEquals("detail", new java.security.cert.CertificateExpiredException("detail").getMessage());
    }

    @Test
    void checkCertificateNotYetValidException() throws Exception {
        assertNull(new java.security.cert.CertificateNotYetValidException().getMessage());
        assertEquals("detail", new java.security.cert.CertificateNotYetValidException("detail").getMessage());
    }

    @Test
    void checkDateTimeParseException() throws Exception {
        assertEquals("detail", new java.time.format.DateTimeParseException("detail", "sample", 1).getMessage());
        assertEquals("detail", new java.time.format.DateTimeParseException("detail", "sample", 1, new IllegalStateException("inner")).getMessage());
        assertEquals("inner", new java.time.format.DateTimeParseException("detail", "sample", 1, new IllegalStateException("inner")).getCause().getMessage());
    }

    @Test
    void checkEmptyStackException() throws Exception {
        assertNull(new java.util.EmptyStackException().getMessage());
    }

    @Test
    void checkFormatterClosedException() throws Exception {
        assertNull(new java.util.FormatterClosedException().getMessage());
    }

    @Test
    void checkInputMismatchException() throws Exception {
        assertNull(new java.util.InputMismatchException().getMessage());
    }

    @Test
    void checkInvalidPropertiesFormatException() throws Exception {
        assertEquals("java.lang.IllegalStateException: inner", new java.util.InvalidPropertiesFormatException(new IllegalStateException("inner")).getMessage());
        assertEquals("inner", new java.util.InvalidPropertiesFormatException(new IllegalStateException("inner")).getCause().getMessage());
        assertEquals("detail", new java.util.InvalidPropertiesFormatException("detail").getMessage());
    }

    @Test
    void checkTooManyListenersException() throws Exception {
        assertNull(new java.util.TooManyListenersException().getMessage());
    }

    @Test
    void checkCompletionException() throws Exception {
        assertEquals("detail", new java.util.concurrent.CompletionException("detail", new IllegalStateException("inner")).getMessage());
        assertEquals("inner", new java.util.concurrent.CompletionException("detail", new IllegalStateException("inner")).getCause().getMessage());
    }

    @Test
    void checkExecutionException() throws Exception {
        assertEquals("detail", new java.util.concurrent.ExecutionException("detail", new IllegalStateException("inner")).getMessage());
        assertEquals("inner", new java.util.concurrent.ExecutionException("detail", new IllegalStateException("inner")).getCause().getMessage());
        assertEquals("java.lang.IllegalStateException: inner", new java.util.concurrent.ExecutionException(new IllegalStateException("inner")).getMessage());
        assertEquals("inner", new java.util.concurrent.ExecutionException(new IllegalStateException("inner")).getCause().getMessage());
    }

    @Test
    void checkJarException() throws Exception {
        assertNull(new java.util.jar.JarException().getMessage());
    }

    @Test
    void checkPatternSyntaxException() throws Exception {
        assertEquals("detail near index 1\ndetail\n ^", new java.util.regex.PatternSyntaxException("detail", "detail", 1).getMessage());
    }

    @Test
    void checkDataFormatException() throws Exception {
        assertNull(new java.util.zip.DataFormatException().getMessage());
    }

    @Test
    void checkZipException() throws Exception {
        assertNull(new java.util.zip.ZipException().getMessage());
    }

    @Test
    void checkSSLProtocolException() throws Exception {
        assertEquals("detail", new javax.net.ssl.SSLProtocolException("detail").getMessage());
    }

    @Test
    void checkDestroyFailedException() throws Exception {
        assertNull(new javax.security.auth.DestroyFailedException().getMessage());
        assertEquals("detail", new javax.security.auth.DestroyFailedException("detail").getMessage());
    }

    @Test
    void checkRefreshFailedException() throws Exception {
        assertNull(new javax.security.auth.RefreshFailedException().getMessage());
        assertEquals("detail", new javax.security.auth.RefreshFailedException("detail").getMessage());
    }

    @Test
    void checkAccountException() throws Exception {
        assertNull(new javax.security.auth.login.AccountException().getMessage());
        assertEquals("detail", new javax.security.auth.login.AccountException("detail").getMessage());
    }

    @Test
    void checkAccountExpiredException() throws Exception {
        assertNull(new javax.security.auth.login.AccountExpiredException().getMessage());
        assertEquals("detail", new javax.security.auth.login.AccountExpiredException("detail").getMessage());
    }

    @Test
    void checkAccountLockedException() throws Exception {
        assertNull(new javax.security.auth.login.AccountLockedException().getMessage());
        assertEquals("detail", new javax.security.auth.login.AccountLockedException("detail").getMessage());
    }

    @Test
    void checkAccountNotFoundException() throws Exception {
        assertNull(new javax.security.auth.login.AccountNotFoundException().getMessage());
        assertEquals("detail", new javax.security.auth.login.AccountNotFoundException("detail").getMessage());
    }

    @Test
    void checkCredentialException() throws Exception {
        assertNull(new javax.security.auth.login.CredentialException().getMessage());
        assertEquals("detail", new javax.security.auth.login.CredentialException("detail").getMessage());
    }

    @Test
    void checkCredentialExpiredException() throws Exception {
        assertNull(new javax.security.auth.login.CredentialExpiredException().getMessage());
        assertEquals("detail", new javax.security.auth.login.CredentialExpiredException("detail").getMessage());
    }

    @Test
    void checkCredentialNotFoundException() throws Exception {
        assertNull(new javax.security.auth.login.CredentialNotFoundException().getMessage());
        assertEquals("detail", new javax.security.auth.login.CredentialNotFoundException("detail").getMessage());
    }

    @Test
    void checkFailedLoginException() throws Exception {
        assertNull(new javax.security.auth.login.FailedLoginException().getMessage());
    }

    @Test
    void checkLoginException() throws Exception {
        assertNull(new javax.security.auth.login.LoginException().getMessage());
    }

    @Test
    void checkCertificateEncodingException74() throws Exception {
        assertNull(new javax.security.cert.CertificateEncodingException().getMessage());
    }

    @Test
    void checkCertificateException75() throws Exception {
        assertNull(new javax.security.cert.CertificateException().getMessage());
        assertEquals("detail", new javax.security.cert.CertificateException("detail").getMessage());
    }

    @Test
    void checkCertificateExpiredException76() throws Exception {
        assertNull(new javax.security.cert.CertificateExpiredException().getMessage());
    }

    @Test
    void checkCertificateNotYetValidException77() throws Exception {
        assertNull(new javax.security.cert.CertificateNotYetValidException().getMessage());
    }

    @Test
    void checkCertificateParsingException() throws Exception {
        assertNull(new javax.security.cert.CertificateParsingException().getMessage());
    }

    @Test
    void checkAWTException() throws Exception {
        assertEquals("detail", new java.awt.AWTException("detail").getMessage());
    }

    @Test
    void checkFontFormatException() throws Exception {
        assertEquals("detail", new java.awt.FontFormatException("detail").getMessage());
    }

    @Test
    void checkNoninvertibleTransformException() throws Exception {
        assertEquals("detail", new java.awt.geom.NoninvertibleTransformException("detail").getMessage());
    }

    @Test
    void checkRasterFormatException() throws Exception {
        assertEquals("detail", new java.awt.image.RasterFormatException("detail").getMessage());
    }

    @Test
    void checkPrinterAbortException() throws Exception {
        assertNull(new java.awt.print.PrinterAbortException().getMessage());
    }

    @Test
    void checkPrinterException() throws Exception {
        assertNull(new java.awt.print.PrinterException().getMessage());
    }

    @Test
    void checkIIOException() throws Exception {
        assertEquals("detail", new javax.imageio.IIOException("detail").getMessage());
        assertEquals("detail", new javax.imageio.IIOException("detail", new IllegalStateException("inner")).getMessage());
        assertEquals("inner", new javax.imageio.IIOException("detail", new IllegalStateException("inner")).getCause().getMessage());
    }

    @Test
    void checkPrintException() throws Exception {
        assertNull(new javax.print.PrintException().getMessage());
        assertEquals("detail", new javax.print.PrintException("detail").getMessage());
        assertEquals("java.lang.Exception: inner", new javax.print.PrintException(new Exception("inner")).getMessage());
        assertEquals("inner", new javax.print.PrintException(new Exception("inner")).getCause().getMessage());
        assertEquals("detail", new javax.print.PrintException("detail", new Exception("inner")).getMessage());
        assertEquals("inner", new javax.print.PrintException("detail", new Exception("inner")).getCause().getMessage());
    }

    @Test
    void checkUnmodifiableSetException() throws Exception {
        assertNull(new javax.print.attribute.UnmodifiableSetException().getMessage());
        assertEquals("detail", new javax.print.attribute.UnmodifiableSetException("detail").getMessage());
    }

    @Test
    void checkInvalidMidiDataException() throws Exception {
        assertNull(new javax.sound.midi.InvalidMidiDataException().getMessage());
    }

    @Test
    void checkMidiUnavailableException() throws Exception {
        assertNull(new javax.sound.midi.MidiUnavailableException().getMessage());
    }

    @Test
    void checkLineUnavailableException() throws Exception {
        assertNull(new javax.sound.sampled.LineUnavailableException().getMessage());
    }

    @Test
    void checkUnsupportedAudioFileException() throws Exception {
        assertNull(new javax.sound.sampled.UnsupportedAudioFileException().getMessage());
    }

    @Test
    void checkInstanceAlreadyExistsException() throws Exception {
        assertNull(new javax.management.InstanceAlreadyExistsException().getMessage());
        assertEquals("detail", new javax.management.InstanceAlreadyExistsException("detail").getMessage());
    }

    @Test
    void checkInstanceNotFoundException() throws Exception {
        assertNull(new javax.management.InstanceNotFoundException().getMessage());
    }

    @Test
    void checkIntrospectionException() throws Exception {
        assertNull(new javax.management.IntrospectionException().getMessage());
    }

    @Test
    void checkInvalidAttributeValueException() throws Exception {
        assertNull(new javax.management.InvalidAttributeValueException().getMessage());
        assertEquals("detail", new javax.management.InvalidAttributeValueException("detail").getMessage());
    }

    @Test
    void checkJMException() throws Exception {
        assertNull(new javax.management.JMException().getMessage());
        assertEquals("detail", new javax.management.JMException("detail").getMessage());
    }

    @Test
    void checkJMRuntimeException() throws Exception {
        assertNull(new javax.management.JMRuntimeException().getMessage());
    }

    @Test
    void checkListenerNotFoundException() throws Exception {
        assertEquals("detail", new javax.management.ListenerNotFoundException("detail").getMessage());
    }

    @Test
    void checkMBeanRegistrationException() throws Exception {
        assertNull(new javax.management.MBeanRegistrationException(new Exception("inner")).getMessage());
        assertEquals("inner", new javax.management.MBeanRegistrationException(new Exception("inner")).getCause().getMessage());
    }

    @Test
    void checkMalformedObjectNameException() throws Exception {
        assertNull(new javax.management.MalformedObjectNameException().getMessage());
        assertEquals("detail", new javax.management.MalformedObjectNameException("detail").getMessage());
    }

    @Test
    void checkNotCompliantMBeanException() throws Exception {
        assertNull(new javax.management.NotCompliantMBeanException().getMessage());
        assertEquals("detail", new javax.management.NotCompliantMBeanException("detail").getMessage());
    }

    @Test
    void checkOperationsException() throws Exception {
        assertNull(new javax.management.OperationsException().getMessage());
        assertEquals("detail", new javax.management.OperationsException("detail").getMessage());
    }

    @Test
    void checkRuntimeMBeanException() throws Exception {
        assertNull(new javax.management.RuntimeMBeanException(new IllegalStateException("inner")).getMessage());
        assertEquals("inner", new javax.management.RuntimeMBeanException(new IllegalStateException("inner")).getCause().getMessage());
    }

    @Test
    void checkRuntimeOperationsException() throws Exception {
        assertEquals("detail", new javax.management.RuntimeOperationsException(new IllegalStateException("inner"), "detail").getMessage());
        assertEquals("inner", new javax.management.RuntimeOperationsException(new IllegalStateException("inner"), "detail").getCause().getMessage());
    }

    @Test
    void checkServiceNotFoundException() throws Exception {
        assertNull(new javax.management.ServiceNotFoundException().getMessage());
    }

    @Test
    void checkMonitorSettingException() throws Exception {
        assertNull(new javax.management.monitor.MonitorSettingException().getMessage());
    }

    @Test
    void checkInvalidKeyException() throws Exception {
        assertNull(new javax.management.openmbean.InvalidKeyException().getMessage());
    }

    @Test
    void checkInvalidOpenTypeException() throws Exception {
        assertNull(new javax.management.openmbean.InvalidOpenTypeException().getMessage());
    }

    @Test
    void checkInvalidRelationIdException() throws Exception {
        assertNull(new javax.management.relation.InvalidRelationIdException().getMessage());
        assertEquals("detail", new javax.management.relation.InvalidRelationIdException("detail").getMessage());
    }

    @Test
    void checkInvalidRelationServiceException() throws Exception {
        assertNull(new javax.management.relation.InvalidRelationServiceException().getMessage());
        assertEquals("detail", new javax.management.relation.InvalidRelationServiceException("detail").getMessage());
    }

    @Test
    void checkInvalidRelationTypeException() throws Exception {
        assertNull(new javax.management.relation.InvalidRelationTypeException().getMessage());
        assertEquals("detail", new javax.management.relation.InvalidRelationTypeException("detail").getMessage());
    }

    @Test
    void checkInvalidRoleInfoException() throws Exception {
        assertNull(new javax.management.relation.InvalidRoleInfoException().getMessage());
        assertEquals("detail", new javax.management.relation.InvalidRoleInfoException("detail").getMessage());
    }

    @Test
    void checkInvalidRoleValueException() throws Exception {
        assertNull(new javax.management.relation.InvalidRoleValueException().getMessage());
    }

    @Test
    void checkRelationException() throws Exception {
        assertNull(new javax.management.relation.RelationException().getMessage());
        assertEquals("detail", new javax.management.relation.RelationException("detail").getMessage());
    }

    @Test
    void checkRelationNotFoundException() throws Exception {
        assertNull(new javax.management.relation.RelationNotFoundException().getMessage());
        assertEquals("detail", new javax.management.relation.RelationNotFoundException("detail").getMessage());
    }

    @Test
    void checkRelationServiceNotRegisteredException() throws Exception {
        assertNull(new javax.management.relation.RelationServiceNotRegisteredException().getMessage());
        assertEquals("detail", new javax.management.relation.RelationServiceNotRegisteredException("detail").getMessage());
    }

    @Test
    void checkRelationTypeNotFoundException() throws Exception {
        assertNull(new javax.management.relation.RelationTypeNotFoundException().getMessage());
        assertEquals("detail", new javax.management.relation.RelationTypeNotFoundException("detail").getMessage());
    }

    @Test
    void checkRoleInfoNotFoundException() throws Exception {
        assertNull(new javax.management.relation.RoleInfoNotFoundException().getMessage());
        assertEquals("detail", new javax.management.relation.RoleInfoNotFoundException("detail").getMessage());
    }

    @Test
    void checkRoleNotFoundException() throws Exception {
        assertNull(new javax.management.relation.RoleNotFoundException().getMessage());
    }

    @Test
    void checkAuthenticationException() throws Exception {
        assertEquals("detail", new javax.naming.AuthenticationException("detail").getMessage());
        assertNull(new javax.naming.AuthenticationException("detail").getRemainingName());
        assertNull(new javax.naming.AuthenticationException().getMessage());
        assertNull(new javax.naming.AuthenticationException().getRemainingName());
    }

    @Test
    void checkAuthenticationNotSupportedException() throws Exception {
        assertEquals("detail", new javax.naming.AuthenticationNotSupportedException("detail").getMessage());
        assertNull(new javax.naming.AuthenticationNotSupportedException("detail").getRemainingName());
        assertNull(new javax.naming.AuthenticationNotSupportedException().getMessage());
        assertNull(new javax.naming.AuthenticationNotSupportedException().getRemainingName());
    }

    @Test
    void checkCommunicationException() throws Exception {
        assertEquals("detail", new javax.naming.CommunicationException("detail").getMessage());
        assertNull(new javax.naming.CommunicationException("detail").getRemainingName());
        assertNull(new javax.naming.CommunicationException().getMessage());
        assertNull(new javax.naming.CommunicationException().getRemainingName());
    }

    @Test
    void checkConfigurationException() throws Exception {
        assertEquals("detail", new javax.naming.ConfigurationException("detail").getMessage());
        assertNull(new javax.naming.ConfigurationException("detail").getRemainingName());
        assertNull(new javax.naming.ConfigurationException().getMessage());
        assertNull(new javax.naming.ConfigurationException().getRemainingName());
    }

    @Test
    void checkContextNotEmptyException() throws Exception {
        assertEquals("detail", new javax.naming.ContextNotEmptyException("detail").getMessage());
        assertNull(new javax.naming.ContextNotEmptyException("detail").getRemainingName());
        assertNull(new javax.naming.ContextNotEmptyException().getMessage());
        assertNull(new javax.naming.ContextNotEmptyException().getRemainingName());
    }

    @Test
    void checkInsufficientResourcesException() throws Exception {
        assertEquals("detail", new javax.naming.InsufficientResourcesException("detail").getMessage());
        assertNull(new javax.naming.InsufficientResourcesException("detail").getRemainingName());
        assertNull(new javax.naming.InsufficientResourcesException().getMessage());
        assertNull(new javax.naming.InsufficientResourcesException().getRemainingName());
    }

    @Test
    void checkInterruptedNamingException() throws Exception {
        assertEquals("detail", new javax.naming.InterruptedNamingException("detail").getMessage());
        assertNull(new javax.naming.InterruptedNamingException("detail").getRemainingName());
        assertNull(new javax.naming.InterruptedNamingException().getMessage());
        assertNull(new javax.naming.InterruptedNamingException().getRemainingName());
    }

    @Test
    void checkInvalidNameException() throws Exception {
        assertNull(new javax.naming.InvalidNameException().getMessage());
        assertNull(new javax.naming.InvalidNameException().getRemainingName());
    }

    @Test
    void checkLimitExceededException() throws Exception {
        assertNull(new javax.naming.LimitExceededException().getMessage());
        assertNull(new javax.naming.LimitExceededException().getRemainingName());
        assertEquals("detail", new javax.naming.LimitExceededException("detail").getMessage());
        assertNull(new javax.naming.LimitExceededException("detail").getRemainingName());
    }

    @Test
    void checkLinkException() throws Exception {
        assertEquals("detail", new javax.naming.LinkException("detail").getMessage());
        assertNull(new javax.naming.LinkException("detail").getRemainingName());
        assertNull(new javax.naming.LinkException().getMessage());
        assertNull(new javax.naming.LinkException().getRemainingName());
    }

    @Test
    void checkLinkLoopException() throws Exception {
        assertEquals("detail", new javax.naming.LinkLoopException("detail").getMessage());
        assertNull(new javax.naming.LinkLoopException("detail").getRemainingName());
        assertNull(new javax.naming.LinkLoopException().getMessage());
        assertNull(new javax.naming.LinkLoopException().getRemainingName());
    }

    @Test
    void checkMalformedLinkException() throws Exception {
        assertEquals("detail", new javax.naming.MalformedLinkException("detail").getMessage());
        assertNull(new javax.naming.MalformedLinkException("detail").getRemainingName());
        assertNull(new javax.naming.MalformedLinkException().getMessage());
        assertNull(new javax.naming.MalformedLinkException().getRemainingName());
    }

    @Test
    void checkNameAlreadyBoundException() throws Exception {
        assertNull(new javax.naming.NameAlreadyBoundException().getMessage());
        assertNull(new javax.naming.NameAlreadyBoundException().getRemainingName());
    }

    @Test
    void checkNameNotFoundException() throws Exception {
        assertNull(new javax.naming.NameNotFoundException().getMessage());
        assertNull(new javax.naming.NameNotFoundException().getRemainingName());
    }

    @Test
    void checkNoInitialContextException() throws Exception {
        assertNull(new javax.naming.NoInitialContextException().getMessage());
        assertNull(new javax.naming.NoInitialContextException().getRemainingName());
        assertEquals("detail", new javax.naming.NoInitialContextException("detail").getMessage());
        assertNull(new javax.naming.NoInitialContextException("detail").getRemainingName());
    }

    @Test
    void checkNoPermissionException() throws Exception {
        assertEquals("detail", new javax.naming.NoPermissionException("detail").getMessage());
        assertNull(new javax.naming.NoPermissionException("detail").getRemainingName());
        assertNull(new javax.naming.NoPermissionException().getMessage());
        assertNull(new javax.naming.NoPermissionException().getRemainingName());
    }

    @Test
    void checkNotContextException() throws Exception {
        assertEquals("detail", new javax.naming.NotContextException("detail").getMessage());
        assertNull(new javax.naming.NotContextException("detail").getRemainingName());
        assertNull(new javax.naming.NotContextException().getMessage());
        assertNull(new javax.naming.NotContextException().getRemainingName());
    }

    @Test
    void checkOperationNotSupportedException() throws Exception {
        assertNull(new javax.naming.OperationNotSupportedException().getMessage());
        assertNull(new javax.naming.OperationNotSupportedException().getRemainingName());
        assertEquals("detail", new javax.naming.OperationNotSupportedException("detail").getMessage());
        assertNull(new javax.naming.OperationNotSupportedException("detail").getRemainingName());
    }

    @Test
    void checkPartialResultException() throws Exception {
        assertEquals("detail", new javax.naming.PartialResultException("detail").getMessage());
        assertNull(new javax.naming.PartialResultException("detail").getRemainingName());
        assertNull(new javax.naming.PartialResultException().getMessage());
        assertNull(new javax.naming.PartialResultException().getRemainingName());
    }

    @Test
    void checkServiceUnavailableException() throws Exception {
        assertEquals("detail", new javax.naming.ServiceUnavailableException("detail").getMessage());
        assertNull(new javax.naming.ServiceUnavailableException("detail").getRemainingName());
        assertNull(new javax.naming.ServiceUnavailableException().getMessage());
        assertNull(new javax.naming.ServiceUnavailableException().getRemainingName());
    }

    @Test
    void checkSizeLimitExceededException() throws Exception {
        assertNull(new javax.naming.SizeLimitExceededException().getMessage());
        assertNull(new javax.naming.SizeLimitExceededException().getRemainingName());
        assertEquals("detail", new javax.naming.SizeLimitExceededException("detail").getMessage());
        assertNull(new javax.naming.SizeLimitExceededException("detail").getRemainingName());
    }

    @Test
    void checkTimeLimitExceededException() throws Exception {
        assertNull(new javax.naming.TimeLimitExceededException().getMessage());
        assertNull(new javax.naming.TimeLimitExceededException().getRemainingName());
        assertEquals("detail", new javax.naming.TimeLimitExceededException("detail").getMessage());
        assertNull(new javax.naming.TimeLimitExceededException("detail").getRemainingName());
    }

    @Test
    void checkAttributeInUseException() throws Exception {
        assertEquals("detail", new javax.naming.directory.AttributeInUseException("detail").getMessage());
        assertNull(new javax.naming.directory.AttributeInUseException("detail").getRemainingName());
        assertNull(new javax.naming.directory.AttributeInUseException().getMessage());
        assertNull(new javax.naming.directory.AttributeInUseException().getRemainingName());
    }

    @Test
    void checkAttributeModificationException() throws Exception {
        assertEquals("detail", new javax.naming.directory.AttributeModificationException("detail").getMessage());
        assertNull(new javax.naming.directory.AttributeModificationException("detail").getRemainingName());
        assertNull(new javax.naming.directory.AttributeModificationException().getMessage());
        assertNull(new javax.naming.directory.AttributeModificationException().getRemainingName());
    }

    @Test
    void checkInvalidAttributeIdentifierException() throws Exception {
        assertEquals("detail", new javax.naming.directory.InvalidAttributeIdentifierException("detail").getMessage());
        assertNull(new javax.naming.directory.InvalidAttributeIdentifierException("detail").getRemainingName());
        assertNull(new javax.naming.directory.InvalidAttributeIdentifierException().getMessage());
        assertNull(new javax.naming.directory.InvalidAttributeIdentifierException().getRemainingName());
    }

    @Test
    void checkInvalidAttributeValueException145() throws Exception {
        assertEquals("detail", new javax.naming.directory.InvalidAttributeValueException("detail").getMessage());
        assertNull(new javax.naming.directory.InvalidAttributeValueException("detail").getRemainingName());
        assertNull(new javax.naming.directory.InvalidAttributeValueException().getMessage());
        assertNull(new javax.naming.directory.InvalidAttributeValueException().getRemainingName());
    }

    @Test
    void checkInvalidAttributesException() throws Exception {
        assertEquals("detail", new javax.naming.directory.InvalidAttributesException("detail").getMessage());
        assertNull(new javax.naming.directory.InvalidAttributesException("detail").getRemainingName());
        assertNull(new javax.naming.directory.InvalidAttributesException().getMessage());
        assertNull(new javax.naming.directory.InvalidAttributesException().getRemainingName());
    }

    @Test
    void checkInvalidSearchControlsException() throws Exception {
        assertNull(new javax.naming.directory.InvalidSearchControlsException().getMessage());
        assertNull(new javax.naming.directory.InvalidSearchControlsException().getRemainingName());
        assertEquals("detail", new javax.naming.directory.InvalidSearchControlsException("detail").getMessage());
        assertNull(new javax.naming.directory.InvalidSearchControlsException("detail").getRemainingName());
    }

    @Test
    void checkInvalidSearchFilterException() throws Exception {
        assertNull(new javax.naming.directory.InvalidSearchFilterException().getMessage());
        assertNull(new javax.naming.directory.InvalidSearchFilterException().getRemainingName());
        assertEquals("detail", new javax.naming.directory.InvalidSearchFilterException("detail").getMessage());
        assertNull(new javax.naming.directory.InvalidSearchFilterException("detail").getRemainingName());
    }

    @Test
    void checkNoSuchAttributeException() throws Exception {
        assertEquals("detail", new javax.naming.directory.NoSuchAttributeException("detail").getMessage());
        assertNull(new javax.naming.directory.NoSuchAttributeException("detail").getRemainingName());
        assertNull(new javax.naming.directory.NoSuchAttributeException().getMessage());
        assertNull(new javax.naming.directory.NoSuchAttributeException().getRemainingName());
    }

    @Test
    void checkSchemaViolationException() throws Exception {
        assertNull(new javax.naming.directory.SchemaViolationException().getMessage());
        assertNull(new javax.naming.directory.SchemaViolationException().getRemainingName());
        assertEquals("detail", new javax.naming.directory.SchemaViolationException("detail").getMessage());
        assertNull(new javax.naming.directory.SchemaViolationException("detail").getRemainingName());
    }

    @Test
    void checkAccessException() throws Exception {
        assertEquals("detail", new java.rmi.AccessException("detail").getMessage());
    }

    @Test
    void checkAlreadyBoundException() throws Exception {
        assertNull(new java.rmi.AlreadyBoundException().getMessage());
    }

    @Test
    void checkConnectException() throws Exception {
        assertEquals("detail", new java.rmi.ConnectException("detail").getMessage());
    }

    @Test
    void checkConnectIOException() throws Exception {
        assertEquals("detail", new java.rmi.ConnectIOException("detail").getMessage());
    }

    @Test
    void checkMarshalException() throws Exception {
        assertEquals("detail", new java.rmi.MarshalException("detail").getMessage());
    }

    @Test
    void checkRMISecurityException() throws Exception {
        assertEquals("detail", new java.rmi.RMISecurityException("detail").getMessage());
    }

    @Test
    void checkServerException() throws Exception {
        assertEquals("detail", new java.rmi.ServerException("detail").getMessage());
    }

    @Test
    void checkStubNotFoundException() throws Exception {
        assertEquals("detail", new java.rmi.StubNotFoundException("detail").getMessage());
    }

    @Test
    void checkUnexpectedException() throws Exception {
        assertEquals("detail", new java.rmi.UnexpectedException("detail").getMessage());
    }

    @Test
    void checkUnknownHostException() throws Exception {
        assertEquals("detail", new java.rmi.UnknownHostException("detail").getMessage());
    }

    @Test
    void checkExportException() throws Exception {
        assertEquals("detail", new java.rmi.server.ExportException("detail").getMessage());
    }

    @Test
    void checkServerCloneException() throws Exception {
        assertEquals("detail", new java.rmi.server.ServerCloneException("detail").getMessage());
    }

    @Test
    void checkServerNotActiveException() throws Exception {
        assertNull(new java.rmi.server.ServerNotActiveException().getMessage());
    }

    @Test
    void checkSkeletonNotFoundException() throws Exception {
        assertEquals("detail", new java.rmi.server.SkeletonNotFoundException("detail").getMessage());
    }

    @Test
    void checkSocketSecurityException() throws Exception {
        assertEquals("detail", new java.rmi.server.SocketSecurityException("detail").getMessage());
    }

    @Test
    void checkScriptException() throws Exception {
        assertEquals("detail in detail at line number 1", new javax.script.ScriptException("detail", "detail", 1).getMessage());
    }

    @Test
    void checkAuthenticationException167() throws Exception {
        assertNull(new javax.security.sasl.AuthenticationException().getMessage());
        assertEquals("detail", new javax.security.sasl.AuthenticationException("detail").getMessage());
    }

    @Test
    void checkSaslException() throws Exception {
        assertEquals("detail", new javax.security.sasl.SaslException("detail").getMessage());
        assertEquals("detail", new javax.security.sasl.SaslException("detail", new IllegalStateException("inner")).getMessage());
        assertEquals("inner", new javax.security.sasl.SaslException("detail", new IllegalStateException("inner")).getCause().getMessage());
    }

    @Test
    void checkBatchUpdateException() throws Exception {
        assertEquals("detail", new java.sql.BatchUpdateException("detail", "22000", 1, new int[]{1, 1, 1}).getMessage());
        assertEquals("22000", new java.sql.BatchUpdateException("detail", "22000", 1, new int[]{1, 1, 1}).getSQLState());
        assertEquals(1, new java.sql.BatchUpdateException("detail", "22000", 1, new int[]{1, 1, 1}).getErrorCode());
        assertEquals("[[1, 1, 1]]", java.util.Arrays.deepToString(new Object[]{new java.sql.BatchUpdateException("detail", "22000", 1, new int[]{1, 1, 1}).getLargeUpdateCounts()}));
        assertEquals("detail", new java.sql.BatchUpdateException("detail", "22000", new int[]{1, 1, 1}).getMessage());
        assertEquals("22000", new java.sql.BatchUpdateException("detail", "22000", new int[]{1, 1, 1}).getSQLState());
        assertEquals(0, new java.sql.BatchUpdateException("detail", "22000", new int[]{1, 1, 1}).getErrorCode());
        assertEquals("[[1, 1, 1]]", java.util.Arrays.deepToString(new Object[]{new java.sql.BatchUpdateException("detail", "22000", new int[]{1, 1, 1}).getLargeUpdateCounts()}));
        assertEquals("detail", new java.sql.BatchUpdateException("detail", new int[]{1, 1, 1}).getMessage());
        assertNull(new java.sql.BatchUpdateException("detail", new int[]{1, 1, 1}).getSQLState());
        assertEquals(0, new java.sql.BatchUpdateException("detail", new int[]{1, 1, 1}).getErrorCode());
        assertEquals("[[1, 1, 1]]", java.util.Arrays.deepToString(new Object[]{new java.sql.BatchUpdateException("detail", new int[]{1, 1, 1}).getLargeUpdateCounts()}));
        assertEquals("java.lang.IllegalStateException: inner", new java.sql.BatchUpdateException(new int[]{1, 1, 1}, new IllegalStateException("inner")).getMessage());
        assertEquals("inner", new java.sql.BatchUpdateException(new int[]{1, 1, 1}, new IllegalStateException("inner")).getCause().getMessage());
        assertNull(new java.sql.BatchUpdateException(new int[]{1, 1, 1}, new IllegalStateException("inner")).getSQLState());
        assertEquals(0, new java.sql.BatchUpdateException(new int[]{1, 1, 1}, new IllegalStateException("inner")).getErrorCode());
        assertEquals("[[1, 1, 1]]", java.util.Arrays.deepToString(new Object[]{new java.sql.BatchUpdateException(new int[]{1, 1, 1}, new IllegalStateException("inner")).getLargeUpdateCounts()}));
        assertEquals("detail", new java.sql.BatchUpdateException("detail", new int[]{1, 1, 1}, new IllegalStateException("inner")).getMessage());
        assertEquals("inner", new java.sql.BatchUpdateException("detail", new int[]{1, 1, 1}, new IllegalStateException("inner")).getCause().getMessage());
        assertNull(new java.sql.BatchUpdateException("detail", new int[]{1, 1, 1}, new IllegalStateException("inner")).getSQLState());
        assertEquals(0, new java.sql.BatchUpdateException("detail", new int[]{1, 1, 1}, new IllegalStateException("inner")).getErrorCode());
        assertEquals("[[1, 1, 1]]", java.util.Arrays.deepToString(new Object[]{new java.sql.BatchUpdateException("detail", new int[]{1, 1, 1}, new IllegalStateException("inner")).getLargeUpdateCounts()}));
        assertEquals("detail", new java.sql.BatchUpdateException("detail", "22000", new int[]{1, 1, 1}, new IllegalStateException("inner")).getMessage());
        assertEquals("inner", new java.sql.BatchUpdateException("detail", "22000", new int[]{1, 1, 1}, new IllegalStateException("inner")).getCause().getMessage());
        assertEquals("22000", new java.sql.BatchUpdateException("detail", "22000", new int[]{1, 1, 1}, new IllegalStateException("inner")).getSQLState());
        assertEquals(0, new java.sql.BatchUpdateException("detail", "22000", new int[]{1, 1, 1}, new IllegalStateException("inner")).getErrorCode());
        assertEquals("[[1, 1, 1]]", java.util.Arrays.deepToString(new Object[]{new java.sql.BatchUpdateException("detail", "22000", new int[]{1, 1, 1}, new IllegalStateException("inner")).getLargeUpdateCounts()}));
    }

    @Test
    void checkSQLClientInfoException() throws Exception {
        assertNull(new java.sql.SQLClientInfoException(Map.of("name", java.sql.ClientInfoStatus.REASON_UNKNOWN)).getMessage());
        assertNull(new java.sql.SQLClientInfoException(Map.of("name", java.sql.ClientInfoStatus.REASON_UNKNOWN)).getSQLState());
        assertEquals(0, new java.sql.SQLClientInfoException(Map.of("name", java.sql.ClientInfoStatus.REASON_UNKNOWN)).getErrorCode());
        assertEquals("java.lang.IllegalStateException: inner", new java.sql.SQLClientInfoException(Map.of("name", java.sql.ClientInfoStatus.REASON_UNKNOWN), new IllegalStateException("inner")).getMessage());
        assertEquals("inner", new java.sql.SQLClientInfoException(Map.of("name", java.sql.ClientInfoStatus.REASON_UNKNOWN), new IllegalStateException("inner")).getCause().getMessage());
        assertNull(new java.sql.SQLClientInfoException(Map.of("name", java.sql.ClientInfoStatus.REASON_UNKNOWN), new IllegalStateException("inner")).getSQLState());
        assertEquals(0, new java.sql.SQLClientInfoException(Map.of("name", java.sql.ClientInfoStatus.REASON_UNKNOWN), new IllegalStateException("inner")).getErrorCode());
        assertEquals("detail", new java.sql.SQLClientInfoException("detail", Map.of("name", java.sql.ClientInfoStatus.REASON_UNKNOWN)).getMessage());
        assertNull(new java.sql.SQLClientInfoException("detail", Map.of("name", java.sql.ClientInfoStatus.REASON_UNKNOWN)).getSQLState());
        assertEquals(0, new java.sql.SQLClientInfoException("detail", Map.of("name", java.sql.ClientInfoStatus.REASON_UNKNOWN)).getErrorCode());
        assertEquals("detail", new java.sql.SQLClientInfoException("detail", Map.of("name", java.sql.ClientInfoStatus.REASON_UNKNOWN), new IllegalStateException("inner")).getMessage());
        assertEquals("inner", new java.sql.SQLClientInfoException("detail", Map.of("name", java.sql.ClientInfoStatus.REASON_UNKNOWN), new IllegalStateException("inner")).getCause().getMessage());
        assertNull(new java.sql.SQLClientInfoException("detail", Map.of("name", java.sql.ClientInfoStatus.REASON_UNKNOWN), new IllegalStateException("inner")).getSQLState());
        assertEquals(0, new java.sql.SQLClientInfoException("detail", Map.of("name", java.sql.ClientInfoStatus.REASON_UNKNOWN), new IllegalStateException("inner")).getErrorCode());
        assertEquals("detail", new java.sql.SQLClientInfoException("detail", "22000", Map.of("name", java.sql.ClientInfoStatus.REASON_UNKNOWN)).getMessage());
        assertEquals("22000", new java.sql.SQLClientInfoException("detail", "22000", Map.of("name", java.sql.ClientInfoStatus.REASON_UNKNOWN)).getSQLState());
        assertEquals(0, new java.sql.SQLClientInfoException("detail", "22000", Map.of("name", java.sql.ClientInfoStatus.REASON_UNKNOWN)).getErrorCode());
        assertEquals("detail", new java.sql.SQLClientInfoException("detail", "22000", Map.of("name", java.sql.ClientInfoStatus.REASON_UNKNOWN), new IllegalStateException("inner")).getMessage());
        assertEquals("inner", new java.sql.SQLClientInfoException("detail", "22000", Map.of("name", java.sql.ClientInfoStatus.REASON_UNKNOWN), new IllegalStateException("inner")).getCause().getMessage());
        assertEquals("22000", new java.sql.SQLClientInfoException("detail", "22000", Map.of("name", java.sql.ClientInfoStatus.REASON_UNKNOWN), new IllegalStateException("inner")).getSQLState());
        assertEquals(0, new java.sql.SQLClientInfoException("detail", "22000", Map.of("name", java.sql.ClientInfoStatus.REASON_UNKNOWN), new IllegalStateException("inner")).getErrorCode());
        assertEquals("detail", new java.sql.SQLClientInfoException("detail", "22000", 1, Map.of("name", java.sql.ClientInfoStatus.REASON_UNKNOWN)).getMessage());
        assertEquals("22000", new java.sql.SQLClientInfoException("detail", "22000", 1, Map.of("name", java.sql.ClientInfoStatus.REASON_UNKNOWN)).getSQLState());
        assertEquals(1, new java.sql.SQLClientInfoException("detail", "22000", 1, Map.of("name", java.sql.ClientInfoStatus.REASON_UNKNOWN)).getErrorCode());
    }

    @Test
    void checkRowSetWarning() throws Exception {
        assertNull(new javax.sql.rowset.RowSetWarning().getMessage());
        assertEquals("detail", new javax.sql.rowset.RowSetWarning("detail", "detail").getMessage());
    }

    @Test
    void checkSerialException() throws Exception {
        assertNull(new javax.sql.rowset.serial.SerialException().getMessage());
    }

    @Test
    void checkSyncFactoryException() throws Exception {
        assertNull(new javax.sql.rowset.spi.SyncFactoryException().getMessage());
    }

    @Test
    void checkXAException() throws Exception {
        assertNull(new javax.transaction.xa.XAException().getMessage());
    }

    @Test
    void checkDatatypeConfigurationException() throws Exception {
        assertNull(new javax.xml.datatype.DatatypeConfigurationException().getMessage());
        assertEquals("detail", new javax.xml.datatype.DatatypeConfigurationException("detail").getMessage());
        assertEquals("detail", new javax.xml.datatype.DatatypeConfigurationException("detail", new IllegalStateException("inner")).getMessage());
        assertEquals("inner", new javax.xml.datatype.DatatypeConfigurationException("detail", new IllegalStateException("inner")).getCause().getMessage());
        assertEquals("java.lang.IllegalStateException: inner", new javax.xml.datatype.DatatypeConfigurationException(new IllegalStateException("inner")).getMessage());
        assertEquals("inner", new javax.xml.datatype.DatatypeConfigurationException(new IllegalStateException("inner")).getCause().getMessage());
    }

    @Test
    void checkFactoryConfigurationError() throws Exception {
        assertNull(new javax.xml.parsers.FactoryConfigurationError().getMessage());
        assertEquals("detail", new javax.xml.parsers.FactoryConfigurationError("detail").getMessage());
    }

    @Test
    void checkParserConfigurationException() throws Exception {
        assertNull(new javax.xml.parsers.ParserConfigurationException().getMessage());
        assertEquals("detail", new javax.xml.parsers.ParserConfigurationException("detail").getMessage());
    }

    @Test
    void checkXMLStreamException() throws Exception {
        assertNull(new javax.xml.stream.XMLStreamException().getMessage());
        assertEquals("detail", new javax.xml.stream.XMLStreamException("detail").getMessage());
    }

    @Test
    void checkTransformerConfigurationException() throws Exception {
        assertEquals("Configuration Error", new javax.xml.transform.TransformerConfigurationException().getMessage());
        assertEquals("detail", new javax.xml.transform.TransformerConfigurationException("detail").getMessage());
        assertEquals("java.lang.IllegalStateException: inner", new javax.xml.transform.TransformerConfigurationException(new IllegalStateException("inner")).getMessage());
        assertEquals("inner", new javax.xml.transform.TransformerConfigurationException(new IllegalStateException("inner")).getCause().getMessage());
        assertEquals("detail", new javax.xml.transform.TransformerConfigurationException("detail", new IllegalStateException("inner")).getMessage());
        assertEquals("inner", new javax.xml.transform.TransformerConfigurationException("detail", new IllegalStateException("inner")).getCause().getMessage());
    }

    @Test
    void checkTransformerException() throws Exception {
        assertEquals("java.lang.IllegalStateException: inner", new javax.xml.transform.TransformerException(new IllegalStateException("inner")).getMessage());
        assertEquals("inner", new javax.xml.transform.TransformerException(new IllegalStateException("inner")).getCause().getMessage());
        assertEquals("detail", new javax.xml.transform.TransformerException("detail", new IllegalStateException("inner")).getMessage());
        assertEquals("inner", new javax.xml.transform.TransformerException("detail", new IllegalStateException("inner")).getCause().getMessage());
    }

    @Test
    void checkTransformerFactoryConfigurationError() throws Exception {
        assertNull(new javax.xml.transform.TransformerFactoryConfigurationError().getMessage());
        assertEquals("detail", new javax.xml.transform.TransformerFactoryConfigurationError("detail").getMessage());
    }

    @Test
    void checkXPathException() throws Exception {
        assertEquals("detail", new javax.xml.xpath.XPathException("detail").getMessage());
        assertEquals("java.lang.IllegalStateException: inner", new javax.xml.xpath.XPathException(new IllegalStateException("inner")).getMessage());
        assertEquals("inner", new javax.xml.xpath.XPathException(new IllegalStateException("inner")).getCause().getMessage());
    }

    @Test
    void checkXPathExpressionException() throws Exception {
        assertEquals("detail", new javax.xml.xpath.XPathExpressionException("detail").getMessage());
        assertEquals("java.lang.IllegalStateException: inner", new javax.xml.xpath.XPathExpressionException(new IllegalStateException("inner")).getMessage());
        assertEquals("inner", new javax.xml.xpath.XPathExpressionException(new IllegalStateException("inner")).getCause().getMessage());
    }

    @Test
    void checkXPathFactoryConfigurationException() throws Exception {
        assertEquals("detail", new javax.xml.xpath.XPathFactoryConfigurationException("detail").getMessage());
        assertEquals("java.lang.IllegalStateException: inner", new javax.xml.xpath.XPathFactoryConfigurationException(new IllegalStateException("inner")).getMessage());
        assertEquals("inner", new javax.xml.xpath.XPathFactoryConfigurationException(new IllegalStateException("inner")).getCause().getMessage());
    }

    @Test
    void checkDOMException() throws Exception {
        assertEquals("detail", new org.w3c.dom.DOMException((short) 2, "detail").getMessage());
    }

    @Test
    void checkEventException() throws Exception {
        assertEquals("detail", new org.w3c.dom.events.EventException((short) 2, "detail").getMessage());
    }

    @Test
    void checkSAXException() throws Exception {
        assertNull(new org.xml.sax.SAXException().getMessage());
    }

    @Test
    void checkSAXNotRecognizedException() throws Exception {
        assertNull(new org.xml.sax.SAXNotRecognizedException().getMessage());
        assertEquals("detail", new org.xml.sax.SAXNotRecognizedException("detail").getMessage());
    }

    @Test
    void checkSAXNotSupportedException() throws Exception {
        assertNull(new org.xml.sax.SAXNotSupportedException().getMessage());
        assertEquals("detail", new org.xml.sax.SAXNotSupportedException("detail").getMessage());
    }

    @Test
    void checkSAXParseException() throws Exception {
        assertEquals("detail", new org.xml.sax.SAXParseException("detail", "detail", "detail", 1, 1, new Exception("inner")).getMessage());
        assertEquals("inner", new org.xml.sax.SAXParseException("detail", "detail", "detail", 1, 1, new Exception("inner")).getCause().getMessage());
    }

    @Test
    void checkKeySelectorException() throws Exception {
        assertNull(new javax.xml.crypto.KeySelectorException().getMessage());
        assertEquals("detail", new javax.xml.crypto.KeySelectorException("detail").getMessage());
        assertEquals("detail", new javax.xml.crypto.KeySelectorException("detail", new IllegalStateException("inner")).getMessage());
        assertEquals("inner", new javax.xml.crypto.KeySelectorException("detail", new IllegalStateException("inner")).getCause().getMessage());
    }

    @Test
    void checkMarshalException192() throws Exception {
        assertNull(new javax.xml.crypto.MarshalException().getMessage());
        assertEquals("detail", new javax.xml.crypto.MarshalException("detail").getMessage());
        assertEquals("detail", new javax.xml.crypto.MarshalException("detail", new IllegalStateException("inner")).getMessage());
        assertEquals("inner", new javax.xml.crypto.MarshalException("detail", new IllegalStateException("inner")).getCause().getMessage());
    }

    @Test
    void checkNoSuchMechanismException() throws Exception {
        assertNull(new javax.xml.crypto.NoSuchMechanismException().getMessage());
        assertEquals("detail", new javax.xml.crypto.NoSuchMechanismException("detail").getMessage());
    }

    @Test
    void checkURIReferenceException() throws Exception {
        assertNull(new javax.xml.crypto.URIReferenceException().getMessage());
        assertEquals("detail", new javax.xml.crypto.URIReferenceException("detail").getMessage());
        assertEquals("detail", new javax.xml.crypto.URIReferenceException("detail", new IllegalStateException("inner")).getMessage());
        assertEquals("inner", new javax.xml.crypto.URIReferenceException("detail", new IllegalStateException("inner")).getCause().getMessage());
    }

    @Test
    void checkTransformException() throws Exception {
        assertNull(new javax.xml.crypto.dsig.TransformException().getMessage());
        assertEquals("detail", new javax.xml.crypto.dsig.TransformException("detail").getMessage());
        assertEquals("detail", new javax.xml.crypto.dsig.TransformException("detail", new IllegalStateException("inner")).getMessage());
        assertEquals("inner", new javax.xml.crypto.dsig.TransformException("detail", new IllegalStateException("inner")).getCause().getMessage());
    }

    @Test
    void checkXMLSignatureException() throws Exception {
        assertNull(new javax.xml.crypto.dsig.XMLSignatureException().getMessage());
        assertEquals("detail", new javax.xml.crypto.dsig.XMLSignatureException("detail").getMessage());
    }

    @Test
    void checkMethodNotFoundException() throws Exception {
        assertNull(new jakarta.el.MethodNotFoundException().getMessage());
    }

    @Test
    void checkPropertyNotFoundException() throws Exception {
        assertNull(new jakarta.el.PropertyNotFoundException().getMessage());
    }

    @Test
    void checkServletException() throws Exception {
        assertNull(new jakarta.servlet.ServletException().getMessage());
    }

    @Test
    void checkProcessingException() throws Exception {
        assertEquals("detail", new jakarta.ws.rs.ProcessingException("detail").getMessage());
        assertEquals("detail", new jakarta.ws.rs.ProcessingException("detail", new IllegalStateException("inner")).getMessage());
        assertEquals("inner", new jakarta.ws.rs.ProcessingException("detail", new IllegalStateException("inner")).getCause().getMessage());
    }

    @Test
    void checkNoContentException() throws Exception {
        assertEquals("detail", new jakarta.ws.rs.core.NoContentException("detail").getMessage());
        assertEquals("java.lang.IllegalStateException: inner", new jakarta.ws.rs.core.NoContentException(new IllegalStateException("inner")).getMessage());
        assertEquals("inner", new jakarta.ws.rs.core.NoContentException(new IllegalStateException("inner")).getCause().getMessage());
    }

    @Test
    void checkUriBuilderException() throws Exception {
        assertNull(new jakarta.ws.rs.core.UriBuilderException().getMessage());
        assertEquals("detail", new jakarta.ws.rs.core.UriBuilderException("detail", new IllegalStateException("inner")).getMessage());
        assertEquals("inner", new jakarta.ws.rs.core.UriBuilderException("detail", new IllegalStateException("inner")).getCause().getMessage());
        assertEquals("java.lang.IllegalStateException: inner", new jakarta.ws.rs.core.UriBuilderException(new IllegalStateException("inner")).getMessage());
        assertEquals("inner", new jakarta.ws.rs.core.UriBuilderException(new IllegalStateException("inner")).getCause().getMessage());
    }

    @Test
    void checkJAXBException() throws Exception {
        assertEquals("detail", new jakarta.xml.bind.JAXBException("detail", "detail").getMessage());
        assertEquals("detail", new jakarta.xml.bind.JAXBException("detail", "detail", new IllegalStateException("inner")).getMessage());
        assertEquals("inner", new jakarta.xml.bind.JAXBException("detail", "detail", new IllegalStateException("inner")).getCause().getMessage());
    }

    @Test
    void checkPropertyException() throws Exception {
        assertEquals("detail", new jakarta.xml.bind.PropertyException("detail", "detail").getMessage());
    }

    @Test
    void checkTypeConstraintException() throws Exception {
        assertEquals("detail", new jakarta.xml.bind.TypeConstraintException("detail").getMessage());
        assertEquals("detail", new jakarta.xml.bind.TypeConstraintException("detail", "detail").getMessage());
        assertEquals("detail", new jakarta.xml.bind.TypeConstraintException("detail", new IllegalStateException("inner")).getMessage());
        assertNull(new jakarta.xml.bind.TypeConstraintException("detail", new IllegalStateException("inner")).getCause());
        assertNull(new jakarta.xml.bind.TypeConstraintException(new IllegalStateException("inner")).getMessage());
        assertNull(new jakarta.xml.bind.TypeConstraintException(new IllegalStateException("inner")).getCause());
    }

    @Test
    void checkUnmarshalException() throws Exception {
        assertEquals("detail", new jakarta.xml.bind.UnmarshalException("detail", "detail").getMessage());
        assertEquals("detail", new jakarta.xml.bind.UnmarshalException("detail", "detail", new IllegalStateException("inner")).getMessage());
        assertEquals("inner", new jakarta.xml.bind.UnmarshalException("detail", "detail", new IllegalStateException("inner")).getCause().getMessage());
    }

    @Test
    void checkValidationException() throws Exception {
        assertEquals("detail", new jakarta.xml.bind.ValidationException("detail", "detail").getMessage());
        assertEquals("detail", new jakarta.xml.bind.ValidationException("detail", "detail", new IllegalStateException("inner")).getMessage());
        assertEquals("inner", new jakarta.xml.bind.ValidationException("detail", "detail", new IllegalStateException("inner")).getCause().getMessage());
    }
}
