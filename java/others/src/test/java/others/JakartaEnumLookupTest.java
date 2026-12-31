// SPDX-License-Identifier: Apache-2.0

package others;

import org.junit.jupiter.api.Test;

import static org.junit.jupiter.api.Assertions.*;

class JakartaEnumLookupTest {
    @Test
    void jakarta_annotation_Resource_AuthenticationType() {
        var values = jakarta.annotation.Resource.AuthenticationType.values();
        assertNotSame(values, jakarta.annotation.Resource.AuthenticationType.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], jakarta.annotation.Resource.AuthenticationType.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> jakarta.annotation.Resource.AuthenticationType.valueOf("not-an-enum-name"));
    }

    @Test
    void jakarta_enterprise_event_Reception() {
        var values = jakarta.enterprise.event.Reception.values();
        assertNotSame(values, jakarta.enterprise.event.Reception.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], jakarta.enterprise.event.Reception.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> jakarta.enterprise.event.Reception.valueOf("not-an-enum-name"));
    }

    @Test
    void jakarta_enterprise_event_TransactionPhase() {
        var values = jakarta.enterprise.event.TransactionPhase.values();
        assertNotSame(values, jakarta.enterprise.event.TransactionPhase.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], jakarta.enterprise.event.TransactionPhase.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> jakarta.enterprise.event.TransactionPhase.valueOf("not-an-enum-name"));
    }

    @Test
    void jakarta_enterprise_inject_spi_InterceptionType() {
        var values = jakarta.enterprise.inject.spi.InterceptionType.values();
        assertNotSame(values, jakarta.enterprise.inject.spi.InterceptionType.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], jakarta.enterprise.inject.spi.InterceptionType.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> jakarta.enterprise.inject.spi.InterceptionType.valueOf("not-an-enum-name"));
    }

    @Test
    void jakarta_enterprise_inject_spi_SessionBeanType() {
        var values = jakarta.enterprise.inject.spi.SessionBeanType.values();
        assertNotSame(values, jakarta.enterprise.inject.spi.SessionBeanType.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], jakarta.enterprise.inject.spi.SessionBeanType.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> jakarta.enterprise.inject.spi.SessionBeanType.valueOf("not-an-enum-name"));
    }

    @Test
    void jakarta_enterprise_lang_model_AnnotationMember_Kind() {
        var values = jakarta.enterprise.lang.model.AnnotationMember.Kind.values();
        assertNotSame(values, jakarta.enterprise.lang.model.AnnotationMember.Kind.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], jakarta.enterprise.lang.model.AnnotationMember.Kind.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> jakarta.enterprise.lang.model.AnnotationMember.Kind.valueOf("not-an-enum-name"));
    }

    @Test
    void jakarta_enterprise_lang_model_declarations_DeclarationInfo_Kind() {
        var values = jakarta.enterprise.lang.model.declarations.DeclarationInfo.Kind.values();
        assertNotSame(values, jakarta.enterprise.lang.model.declarations.DeclarationInfo.Kind.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], jakarta.enterprise.lang.model.declarations.DeclarationInfo.Kind.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> jakarta.enterprise.lang.model.declarations.DeclarationInfo.Kind.valueOf("not-an-enum-name"));
    }

    @Test
    void jakarta_enterprise_lang_model_types_PrimitiveType_PrimitiveKind() {
        var values = jakarta.enterprise.lang.model.types.PrimitiveType.PrimitiveKind.values();
        assertNotSame(values, jakarta.enterprise.lang.model.types.PrimitiveType.PrimitiveKind.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], jakarta.enterprise.lang.model.types.PrimitiveType.PrimitiveKind.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> jakarta.enterprise.lang.model.types.PrimitiveType.PrimitiveKind.valueOf("not-an-enum-name"));
    }

    @Test
    void jakarta_enterprise_lang_model_types_Type_Kind() {
        var values = jakarta.enterprise.lang.model.types.Type.Kind.values();
        assertNotSame(values, jakarta.enterprise.lang.model.types.Type.Kind.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], jakarta.enterprise.lang.model.types.Type.Kind.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> jakarta.enterprise.lang.model.types.Type.Kind.valueOf("not-an-enum-name"));
    }

    @Test
    void jakarta_json_JsonPatch_Operation() {
        var values = jakarta.json.JsonPatch.Operation.values();
        assertNotSame(values, jakarta.json.JsonPatch.Operation.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], jakarta.json.JsonPatch.Operation.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> jakarta.json.JsonPatch.Operation.valueOf("not-an-enum-name"));
    }

    @Test
    void jakarta_json_JsonValue_ValueType() {
        var values = jakarta.json.JsonValue.ValueType.values();
        assertNotSame(values, jakarta.json.JsonValue.ValueType.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], jakarta.json.JsonValue.ValueType.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> jakarta.json.JsonValue.ValueType.valueOf("not-an-enum-name"));
    }

    @Test
    void jakarta_json_stream_JsonParser_Event() {
        var values = jakarta.json.stream.JsonParser.Event.values();
        assertNotSame(values, jakarta.json.stream.JsonParser.Event.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], jakarta.json.stream.JsonParser.Event.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> jakarta.json.stream.JsonParser.Event.valueOf("not-an-enum-name"));
    }

    @Test
    void jakarta_servlet_DispatcherType() {
        var values = jakarta.servlet.DispatcherType.values();
        assertNotSame(values, jakarta.servlet.DispatcherType.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], jakarta.servlet.DispatcherType.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> jakarta.servlet.DispatcherType.valueOf("not-an-enum-name"));
    }

    @Test
    void jakarta_servlet_SessionTrackingMode() {
        var values = jakarta.servlet.SessionTrackingMode.values();
        assertNotSame(values, jakarta.servlet.SessionTrackingMode.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], jakarta.servlet.SessionTrackingMode.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> jakarta.servlet.SessionTrackingMode.valueOf("not-an-enum-name"));
    }

    @Test
    void jakarta_servlet_annotation_ServletSecurity_EmptyRoleSemantic() {
        var values = jakarta.servlet.annotation.ServletSecurity.EmptyRoleSemantic.values();
        assertNotSame(values, jakarta.servlet.annotation.ServletSecurity.EmptyRoleSemantic.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], jakarta.servlet.annotation.ServletSecurity.EmptyRoleSemantic.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> jakarta.servlet.annotation.ServletSecurity.EmptyRoleSemantic.valueOf("not-an-enum-name"));
    }

    @Test
    void jakarta_servlet_annotation_ServletSecurity_TransportGuarantee() {
        var values = jakarta.servlet.annotation.ServletSecurity.TransportGuarantee.values();
        assertNotSame(values, jakarta.servlet.annotation.ServletSecurity.TransportGuarantee.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], jakarta.servlet.annotation.ServletSecurity.TransportGuarantee.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> jakarta.servlet.annotation.ServletSecurity.TransportGuarantee.valueOf("not-an-enum-name"));
    }

    @Test
    void jakarta_servlet_http_MappingMatch() {
        var values = jakarta.servlet.http.MappingMatch.values();
        assertNotSame(values, jakarta.servlet.http.MappingMatch.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], jakarta.servlet.http.MappingMatch.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> jakarta.servlet.http.MappingMatch.valueOf("not-an-enum-name"));
    }

    @Test
    void jakarta_transaction_Transactional_TxType() {
        var values = jakarta.transaction.Transactional.TxType.values();
        assertNotSame(values, jakarta.transaction.Transactional.TxType.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], jakarta.transaction.Transactional.TxType.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> jakarta.transaction.Transactional.TxType.valueOf("not-an-enum-name"));
    }

    @Test
    void jakarta_validation_ConstraintTarget() {
        var values = jakarta.validation.ConstraintTarget.values();
        assertNotSame(values, jakarta.validation.ConstraintTarget.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], jakarta.validation.ConstraintTarget.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> jakarta.validation.ConstraintTarget.valueOf("not-an-enum-name"));
    }

    @Test
    void jakarta_validation_ElementKind() {
        var values = jakarta.validation.ElementKind.values();
        assertNotSame(values, jakarta.validation.ElementKind.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], jakarta.validation.ElementKind.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> jakarta.validation.ElementKind.valueOf("not-an-enum-name"));
    }

    @Test
    void jakarta_validation_constraints_Pattern_Flag() {
        var values = jakarta.validation.constraints.Pattern.Flag.values();
        assertNotSame(values, jakarta.validation.constraints.Pattern.Flag.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], jakarta.validation.constraints.Pattern.Flag.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> jakarta.validation.constraints.Pattern.Flag.valueOf("not-an-enum-name"));
    }

    @Test
    void jakarta_validation_constraintvalidation_ValidationTarget() {
        var values = jakarta.validation.constraintvalidation.ValidationTarget.values();
        assertNotSame(values, jakarta.validation.constraintvalidation.ValidationTarget.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], jakarta.validation.constraintvalidation.ValidationTarget.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> jakarta.validation.constraintvalidation.ValidationTarget.valueOf("not-an-enum-name"));
    }

    @Test
    void jakarta_validation_executable_ExecutableType() {
        var values = jakarta.validation.executable.ExecutableType.values();
        assertNotSame(values, jakarta.validation.executable.ExecutableType.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], jakarta.validation.executable.ExecutableType.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> jakarta.validation.executable.ExecutableType.valueOf("not-an-enum-name"));
    }

    @Test
    void jakarta_validation_metadata_MethodType() {
        var values = jakarta.validation.metadata.MethodType.values();
        assertNotSame(values, jakarta.validation.metadata.MethodType.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], jakarta.validation.metadata.MethodType.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> jakarta.validation.metadata.MethodType.valueOf("not-an-enum-name"));
    }

    @Test
    void jakarta_validation_metadata_Scope() {
        var values = jakarta.validation.metadata.Scope.values();
        assertNotSame(values, jakarta.validation.metadata.Scope.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], jakarta.validation.metadata.Scope.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> jakarta.validation.metadata.Scope.valueOf("not-an-enum-name"));
    }

    @Test
    void jakarta_validation_metadata_ValidateUnwrappedValue() {
        var values = jakarta.validation.metadata.ValidateUnwrappedValue.values();
        assertNotSame(values, jakarta.validation.metadata.ValidateUnwrappedValue.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], jakarta.validation.metadata.ValidateUnwrappedValue.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> jakarta.validation.metadata.ValidateUnwrappedValue.valueOf("not-an-enum-name"));
    }

    @Test
    void jakarta_websocket_CloseReason_CloseCodes() {
        var values = jakarta.websocket.CloseReason.CloseCodes.values();
        assertNotSame(values, jakarta.websocket.CloseReason.CloseCodes.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], jakarta.websocket.CloseReason.CloseCodes.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> jakarta.websocket.CloseReason.CloseCodes.valueOf("not-an-enum-name"));
    }

    @Test
    void jakarta_ws_rs_RuntimeType() {
        var values = jakarta.ws.rs.RuntimeType.values();
        assertNotSame(values, jakarta.ws.rs.RuntimeType.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], jakarta.ws.rs.RuntimeType.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> jakarta.ws.rs.RuntimeType.valueOf("not-an-enum-name"));
    }

    @Test
    void jakarta_ws_rs_SeBootstrap_Configuration_SSLClientAuthentication() {
        var values = jakarta.ws.rs.SeBootstrap.Configuration.SSLClientAuthentication.values();
        assertNotSame(values, jakarta.ws.rs.SeBootstrap.Configuration.SSLClientAuthentication.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], jakarta.ws.rs.SeBootstrap.Configuration.SSLClientAuthentication.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> jakarta.ws.rs.SeBootstrap.Configuration.SSLClientAuthentication.valueOf("not-an-enum-name"));
    }

    @Test
    void jakarta_ws_rs_core_NewCookie_SameSite() {
        var values = jakarta.ws.rs.core.NewCookie.SameSite.values();
        assertNotSame(values, jakarta.ws.rs.core.NewCookie.SameSite.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], jakarta.ws.rs.core.NewCookie.SameSite.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> jakarta.ws.rs.core.NewCookie.SameSite.valueOf("not-an-enum-name"));
    }

    @Test
    void jakarta_ws_rs_core_Response_Status() {
        var values = jakarta.ws.rs.core.Response.Status.values();
        assertNotSame(values, jakarta.ws.rs.core.Response.Status.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], jakarta.ws.rs.core.Response.Status.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> jakarta.ws.rs.core.Response.Status.valueOf("not-an-enum-name"));
    }

    @Test
    void jakarta_ws_rs_core_Response_Status_Family() {
        var values = jakarta.ws.rs.core.Response.Status.Family.values();
        assertNotSame(values, jakarta.ws.rs.core.Response.Status.Family.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], jakarta.ws.rs.core.Response.Status.Family.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> jakarta.ws.rs.core.Response.Status.Family.valueOf("not-an-enum-name"));
    }

    @Test
    void jakarta_xml_bind_annotation_XmlAccessOrder() {
        var values = jakarta.xml.bind.annotation.XmlAccessOrder.values();
        assertNotSame(values, jakarta.xml.bind.annotation.XmlAccessOrder.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], jakarta.xml.bind.annotation.XmlAccessOrder.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> jakarta.xml.bind.annotation.XmlAccessOrder.valueOf("not-an-enum-name"));
    }

    @Test
    void jakarta_xml_bind_annotation_XmlAccessType() {
        var values = jakarta.xml.bind.annotation.XmlAccessType.values();
        assertNotSame(values, jakarta.xml.bind.annotation.XmlAccessType.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], jakarta.xml.bind.annotation.XmlAccessType.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> jakarta.xml.bind.annotation.XmlAccessType.valueOf("not-an-enum-name"));
    }

    @Test
    void jakarta_xml_bind_annotation_XmlNsForm() {
        var values = jakarta.xml.bind.annotation.XmlNsForm.values();
        assertNotSame(values, jakarta.xml.bind.annotation.XmlNsForm.values());
        for (int i = 0; i < values.length; i++) {
            assertEquals(i, values[i].ordinal());
            assertSame(values[i], jakarta.xml.bind.annotation.XmlNsForm.valueOf(values[i].name()));
        }
        assertThrows(IllegalArgumentException.class, () -> jakarta.xml.bind.annotation.XmlNsForm.valueOf("not-an-enum-name"));
    }
}
