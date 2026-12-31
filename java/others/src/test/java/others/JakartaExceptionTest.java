// SPDX-License-Identifier: Apache-2.0

package others;

import org.junit.jupiter.api.Test;

import static org.junit.jupiter.api.Assertions.*;

class JakartaExceptionTest {
    @Test
    void jakarta_el_ELException() {
        Throwable cause = new IllegalStateException("nested");
        var wrapped = new jakarta.el.ELException("detail", cause);
        assertSame(cause, wrapped.getCause());
        assertEquals("detail", wrapped.getMessage());
        assertSame(cause, new jakarta.el.ELException(cause).getCause());
    }

    @Test
    void jakarta_el_MethodNotFoundException() {
        Throwable cause = new IllegalStateException("nested");
        var wrapped = new jakarta.el.MethodNotFoundException("detail", cause);
        assertSame(cause, wrapped.getCause());
        assertEquals("detail", wrapped.getMessage());
        assertSame(cause, new jakarta.el.MethodNotFoundException(cause).getCause());
    }

    @Test
    void jakarta_el_PropertyNotFoundException() {
        Throwable cause = new IllegalStateException("nested");
        assertEquals("detail", new jakarta.el.PropertyNotFoundException("detail").getMessage());
        var wrapped = new jakarta.el.PropertyNotFoundException("detail", cause);
        assertSame(cause, wrapped.getCause());
        assertEquals("detail", wrapped.getMessage());
    }

    @Test
    void jakarta_el_PropertyNotWritableException() {
        Throwable cause = new IllegalStateException("nested");
        assertEquals("detail", new jakarta.el.PropertyNotWritableException("detail").getMessage());
        assertSame(cause, new jakarta.el.PropertyNotWritableException(cause).getCause());
    }

    @Test
    void jakarta_enterprise_context_BusyConversationException() {
        Throwable cause = new IllegalStateException("nested");
        assertEquals("detail", new jakarta.enterprise.context.BusyConversationException("detail").getMessage());
        var wrapped = new jakarta.enterprise.context.BusyConversationException("detail", cause);
        assertSame(cause, wrapped.getCause());
        assertEquals("detail", wrapped.getMessage());
        assertNull(new jakarta.enterprise.context.BusyConversationException().getCause());
    }

    @Test
    void jakarta_enterprise_context_ContextException() {
        Throwable cause = new IllegalStateException("nested");
        assertEquals("detail", new jakarta.enterprise.context.ContextException("detail").getMessage());
        assertSame(cause, new jakarta.enterprise.context.ContextException(cause).getCause());
        assertNull(new jakarta.enterprise.context.ContextException().getCause());
    }

    @Test
    void jakarta_enterprise_context_ContextNotActiveException() {
        Throwable cause = new IllegalStateException("nested");
        assertEquals("detail", new jakarta.enterprise.context.ContextNotActiveException("detail").getMessage());
        var wrapped = new jakarta.enterprise.context.ContextNotActiveException("detail", cause);
        assertSame(cause, wrapped.getCause());
        assertEquals("detail", wrapped.getMessage());
        assertSame(cause, new jakarta.enterprise.context.ContextNotActiveException(cause).getCause());
    }

    @Test
    void jakarta_enterprise_context_NonexistentConversationException() {
        Throwable cause = new IllegalStateException("nested");
        var wrapped = new jakarta.enterprise.context.NonexistentConversationException("detail", cause);
        assertSame(cause, wrapped.getCause());
        assertEquals("detail", wrapped.getMessage());
        assertSame(cause, new jakarta.enterprise.context.NonexistentConversationException(cause).getCause());
        assertNull(new jakarta.enterprise.context.NonexistentConversationException().getCause());
    }

    @Test
    void jakarta_enterprise_event_ObserverException() {
        Throwable cause = new IllegalStateException("nested");
        assertEquals("detail", new jakarta.enterprise.event.ObserverException("detail").getMessage());
        var wrapped = new jakarta.enterprise.event.ObserverException("detail", cause);
        assertSame(cause, wrapped.getCause());
        assertEquals("detail", wrapped.getMessage());
        assertSame(cause, new jakarta.enterprise.event.ObserverException(cause).getCause());
        assertNull(new jakarta.enterprise.event.ObserverException().getCause());
    }

    @Test
    void jakarta_enterprise_inject_AmbiguousResolutionException() {
        Throwable cause = new IllegalStateException("nested");
        assertEquals("detail", new jakarta.enterprise.inject.AmbiguousResolutionException("detail").getMessage());
        var wrapped = new jakarta.enterprise.inject.AmbiguousResolutionException("detail", cause);
        assertSame(cause, wrapped.getCause());
        assertEquals("detail", wrapped.getMessage());
        assertSame(cause, new jakarta.enterprise.inject.AmbiguousResolutionException(cause).getCause());
        assertNull(new jakarta.enterprise.inject.AmbiguousResolutionException().getCause());
    }

    @Test
    void jakarta_enterprise_inject_CreationException() {
        Throwable cause = new IllegalStateException("nested");
        assertEquals("detail", new jakarta.enterprise.inject.CreationException("detail").getMessage());
        var wrapped = new jakarta.enterprise.inject.CreationException("detail", cause);
        assertSame(cause, wrapped.getCause());
        assertEquals("detail", wrapped.getMessage());
        assertSame(cause, new jakarta.enterprise.inject.CreationException(cause).getCause());
        assertNull(new jakarta.enterprise.inject.CreationException().getCause());
    }

    @Test
    void jakarta_enterprise_inject_IllegalProductException() {
        Throwable cause = new IllegalStateException("nested");
        assertEquals("detail", new jakarta.enterprise.inject.IllegalProductException("detail").getMessage());
        var wrapped = new jakarta.enterprise.inject.IllegalProductException("detail", cause);
        assertSame(cause, wrapped.getCause());
        assertEquals("detail", wrapped.getMessage());
        assertSame(cause, new jakarta.enterprise.inject.IllegalProductException(cause).getCause());
        assertNull(new jakarta.enterprise.inject.IllegalProductException().getCause());
    }

    @Test
    void jakarta_enterprise_inject_InjectionException() {
        Throwable cause = new IllegalStateException("nested");
        assertEquals("detail", new jakarta.enterprise.inject.InjectionException("detail").getMessage());
        var wrapped = new jakarta.enterprise.inject.InjectionException("detail", cause);
        assertSame(cause, wrapped.getCause());
        assertEquals("detail", wrapped.getMessage());
        assertSame(cause, new jakarta.enterprise.inject.InjectionException(cause).getCause());
        assertNull(new jakarta.enterprise.inject.InjectionException().getCause());
    }

    @Test
    void jakarta_enterprise_inject_ResolutionException() {
        Throwable cause = new IllegalStateException("nested");
        assertEquals("detail", new jakarta.enterprise.inject.ResolutionException("detail").getMessage());
        var wrapped = new jakarta.enterprise.inject.ResolutionException("detail", cause);
        assertSame(cause, wrapped.getCause());
        assertEquals("detail", wrapped.getMessage());
        assertSame(cause, new jakarta.enterprise.inject.ResolutionException(cause).getCause());
        assertNull(new jakarta.enterprise.inject.ResolutionException().getCause());
    }

    @Test
    void jakarta_enterprise_inject_UnproxyableResolutionException() {
        Throwable cause = new IllegalStateException("nested");
        assertEquals("detail", new jakarta.enterprise.inject.UnproxyableResolutionException("detail").getMessage());
        var wrapped = new jakarta.enterprise.inject.UnproxyableResolutionException("detail", cause);
        assertSame(cause, wrapped.getCause());
        assertEquals("detail", wrapped.getMessage());
        assertSame(cause, new jakarta.enterprise.inject.UnproxyableResolutionException(cause).getCause());
        assertNull(new jakarta.enterprise.inject.UnproxyableResolutionException().getCause());
    }

    @Test
    void jakarta_enterprise_inject_UnsatisfiedResolutionException() {
        Throwable cause = new IllegalStateException("nested");
        assertEquals("detail", new jakarta.enterprise.inject.UnsatisfiedResolutionException("detail").getMessage());
        var wrapped = new jakarta.enterprise.inject.UnsatisfiedResolutionException("detail", cause);
        assertSame(cause, wrapped.getCause());
        assertEquals("detail", wrapped.getMessage());
        assertSame(cause, new jakarta.enterprise.inject.UnsatisfiedResolutionException(cause).getCause());
        assertNull(new jakarta.enterprise.inject.UnsatisfiedResolutionException().getCause());
    }

    @Test
    void jakarta_enterprise_inject_spi_DefinitionException() {
        Throwable cause = new IllegalStateException("nested");
        assertEquals("detail", new jakarta.enterprise.inject.spi.DefinitionException("detail").getMessage());
        assertSame(cause, new jakarta.enterprise.inject.spi.DefinitionException(cause).getCause());
    }

    @Test
    void jakarta_enterprise_inject_spi_DeploymentException() {
        Throwable cause = new IllegalStateException("nested");
        assertEquals("detail", new jakarta.enterprise.inject.spi.DeploymentException("detail").getMessage());
        var wrapped = new jakarta.enterprise.inject.spi.DeploymentException("detail", cause);
        assertSame(cause, wrapped.getCause());
        assertEquals("detail", wrapped.getMessage());
        assertSame(cause, new jakarta.enterprise.inject.spi.DeploymentException(cause).getCause());
    }

    @Test
    void jakarta_json_JsonException() {
        Throwable cause = new IllegalStateException("nested");
        assertEquals("detail", new jakarta.json.JsonException("detail").getMessage());
        var wrapped = new jakarta.json.JsonException("detail", cause);
        assertSame(cause, wrapped.getCause());
        assertEquals("detail", wrapped.getMessage());
    }

    @Test
    void jakarta_json_stream_JsonGenerationException() {
        assertEquals("detail", new jakarta.json.stream.JsonGenerationException("detail").getMessage());
    }

    @Test
    void jakarta_transaction_HeuristicCommitException() {
        assertEquals("detail", new jakarta.transaction.HeuristicCommitException("detail").getMessage());
        assertNull(new jakarta.transaction.HeuristicCommitException().getCause());
    }

    @Test
    void jakarta_transaction_HeuristicMixedException() {
        assertEquals("detail", new jakarta.transaction.HeuristicMixedException("detail").getMessage());
        assertNull(new jakarta.transaction.HeuristicMixedException().getCause());
    }

    @Test
    void jakarta_transaction_HeuristicRollbackException() {
        assertEquals("detail", new jakarta.transaction.HeuristicRollbackException("detail").getMessage());
        assertNull(new jakarta.transaction.HeuristicRollbackException().getCause());
    }

    @Test
    void jakarta_transaction_InvalidTransactionException() {
        assertEquals("detail", new jakarta.transaction.InvalidTransactionException("detail").getMessage());
        assertNull(new jakarta.transaction.InvalidTransactionException().getCause());
    }

    @Test
    void jakarta_transaction_NotSupportedException() {
        assertEquals("detail", new jakarta.transaction.NotSupportedException("detail").getMessage());
        assertNull(new jakarta.transaction.NotSupportedException().getCause());
    }

    @Test
    void jakarta_transaction_RollbackException() {
        assertEquals("detail", new jakarta.transaction.RollbackException("detail").getMessage());
        assertNull(new jakarta.transaction.RollbackException().getCause());
    }

    @Test
    void jakarta_transaction_SystemException() {
        assertEquals("detail", new jakarta.transaction.SystemException("detail").getMessage());
        assertNull(new jakarta.transaction.SystemException().getCause());
    }

    @Test
    void jakarta_transaction_TransactionRequiredException() {
        assertEquals("detail", new jakarta.transaction.TransactionRequiredException("detail").getMessage());
        assertNull(new jakarta.transaction.TransactionRequiredException().getCause());
    }

    @Test
    void jakarta_transaction_TransactionRolledbackException() {
        assertEquals("detail", new jakarta.transaction.TransactionRolledbackException("detail").getMessage());
        assertNull(new jakarta.transaction.TransactionRolledbackException().getCause());
    }

    @Test
    void jakarta_transaction_TransactionalException() {
        Throwable cause = new IllegalStateException("nested");
        var wrapped = new jakarta.transaction.TransactionalException("detail", cause);
        assertSame(cause, wrapped.getCause());
        assertEquals("detail", wrapped.getMessage());
    }

    @Test
    void jakarta_validation_ConstraintDeclarationException() {
        Throwable cause = new IllegalStateException("nested");
        var wrapped = new jakarta.validation.ConstraintDeclarationException("detail", cause);
        assertSame(cause, wrapped.getCause());
        assertEquals("detail", wrapped.getMessage());
        assertSame(cause, new jakarta.validation.ConstraintDeclarationException(cause).getCause());
        assertNull(new jakarta.validation.ConstraintDeclarationException().getCause());
    }

    @Test
    void jakarta_validation_ConstraintDefinitionException() {
        Throwable cause = new IllegalStateException("nested");
        assertEquals("detail", new jakarta.validation.ConstraintDefinitionException("detail").getMessage());
        var wrapped = new jakarta.validation.ConstraintDefinitionException("detail", cause);
        assertSame(cause, wrapped.getCause());
        assertEquals("detail", wrapped.getMessage());
        assertSame(cause, new jakarta.validation.ConstraintDefinitionException(cause).getCause());
        assertNull(new jakarta.validation.ConstraintDefinitionException().getCause());
    }

    @Test
    void jakarta_validation_GroupDefinitionException() {
        Throwable cause = new IllegalStateException("nested");
        assertEquals("detail", new jakarta.validation.GroupDefinitionException("detail").getMessage());
        var wrapped = new jakarta.validation.GroupDefinitionException("detail", cause);
        assertSame(cause, wrapped.getCause());
        assertEquals("detail", wrapped.getMessage());
        assertSame(cause, new jakarta.validation.GroupDefinitionException(cause).getCause());
        assertNull(new jakarta.validation.GroupDefinitionException().getCause());
    }

    @Test
    void jakarta_validation_NoProviderFoundException() {
        Throwable cause = new IllegalStateException("nested");
        assertEquals("detail", new jakarta.validation.NoProviderFoundException("detail").getMessage());
        var wrapped = new jakarta.validation.NoProviderFoundException("detail", cause);
        assertSame(cause, wrapped.getCause());
        assertEquals("detail", wrapped.getMessage());
        assertSame(cause, new jakarta.validation.NoProviderFoundException(cause).getCause());
        assertNull(new jakarta.validation.NoProviderFoundException().getCause());
    }

    @Test
    void jakarta_validation_UnexpectedTypeException() {
        Throwable cause = new IllegalStateException("nested");
        assertEquals("detail", new jakarta.validation.UnexpectedTypeException("detail").getMessage());
        assertSame(cause, new jakarta.validation.UnexpectedTypeException(cause).getCause());
        assertNull(new jakarta.validation.UnexpectedTypeException().getCause());
    }

    @Test
    void jakarta_validation_ValidationException() {
        Throwable cause = new IllegalStateException("nested");
        var wrapped = new jakarta.validation.ValidationException("detail", cause);
        assertSame(cause, wrapped.getCause());
        assertEquals("detail", wrapped.getMessage());
        assertNull(new jakarta.validation.ValidationException().getCause());
    }

    @Test
    void jakarta_validation_valueextraction_ValueExtractorDeclarationException() {
        Throwable cause = new IllegalStateException("nested");
        assertEquals("detail", new jakarta.validation.valueextraction.ValueExtractorDeclarationException("detail").getMessage());
        var wrapped = new jakarta.validation.valueextraction.ValueExtractorDeclarationException("detail", cause);
        assertSame(cause, wrapped.getCause());
        assertEquals("detail", wrapped.getMessage());
        assertSame(cause, new jakarta.validation.valueextraction.ValueExtractorDeclarationException(cause).getCause());
        assertNull(new jakarta.validation.valueextraction.ValueExtractorDeclarationException().getCause());
    }

    @Test
    void jakarta_validation_valueextraction_ValueExtractorDefinitionException() {
        Throwable cause = new IllegalStateException("nested");
        assertEquals("detail", new jakarta.validation.valueextraction.ValueExtractorDefinitionException("detail").getMessage());
        var wrapped = new jakarta.validation.valueextraction.ValueExtractorDefinitionException("detail", cause);
        assertSame(cause, wrapped.getCause());
        assertEquals("detail", wrapped.getMessage());
        assertSame(cause, new jakarta.validation.valueextraction.ValueExtractorDefinitionException(cause).getCause());
        assertNull(new jakarta.validation.valueextraction.ValueExtractorDefinitionException().getCause());
    }

    @Test
    void jakarta_xml_bind_JAXBException() {
        Throwable cause = new IllegalStateException("nested");
        var wrapped = new jakarta.xml.bind.JAXBException("detail", cause);
        assertSame(cause, wrapped.getCause());
        assertEquals("detail", wrapped.getMessage());
        assertSame(cause, new jakarta.xml.bind.JAXBException(cause).getCause());
    }

    @Test
    void jakarta_xml_bind_MarshalException() {
        Throwable cause = new IllegalStateException("nested");
        assertEquals("detail", new jakarta.xml.bind.MarshalException("detail").getMessage());
        var wrapped = new jakarta.xml.bind.MarshalException("detail", cause);
        assertSame(cause, wrapped.getCause());
        assertEquals("detail", wrapped.getMessage());
        assertSame(cause, new jakarta.xml.bind.MarshalException(cause).getCause());
    }

    @Test
    void jakarta_xml_bind_PropertyException() {
        Throwable cause = new IllegalStateException("nested");
        assertEquals("detail", new jakarta.xml.bind.PropertyException("detail").getMessage());
        var wrapped = new jakarta.xml.bind.PropertyException("detail", cause);
        assertSame(cause, wrapped.getCause());
        assertEquals("detail", wrapped.getMessage());
        assertSame(cause, new jakarta.xml.bind.PropertyException(cause).getCause());
    }

    @Test
    void jakarta_xml_bind_UnmarshalException() {
        Throwable cause = new IllegalStateException("nested");
        var wrapped = new jakarta.xml.bind.UnmarshalException("detail", cause);
        assertSame(cause, wrapped.getCause());
        assertEquals("detail", wrapped.getMessage());
    }

    @Test
    void jakarta_xml_bind_ValidationException() {
        Throwable cause = new IllegalStateException("nested");
        assertEquals("detail", new jakarta.xml.bind.ValidationException("detail").getMessage());
        assertSame(cause, new jakarta.xml.bind.ValidationException(cause).getCause());
    }
}
