// SPDX-License-Identifier: Apache-2.0

package others;

import jakarta.ws.rs.core.Response.Status;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.params.ParameterizedTest;
import org.junit.jupiter.params.provider.MethodSource;

import static jakarta.servlet.http.HttpServletResponse.*;
import static org.junit.jupiter.api.Assertions.*;

class HttpStatusTest {
    static Object[][] codes() {
        return new Object[][] {
            {SC_OK, Status.OK, 200},
            {SC_CREATED, Status.CREATED, 201},
            {SC_ACCEPTED, Status.ACCEPTED, 202},
            {SC_NO_CONTENT, Status.NO_CONTENT, 204},
            {SC_RESET_CONTENT, Status.RESET_CONTENT, 205},
            {SC_PARTIAL_CONTENT, Status.PARTIAL_CONTENT, 206},
            {SC_MULTIPLE_CHOICES, Status.MULTIPLE_CHOICES, 300},
            {SC_MOVED_PERMANENTLY, Status.MOVED_PERMANENTLY, 301},
            {SC_FOUND, Status.FOUND, 302},
            {SC_SEE_OTHER, Status.SEE_OTHER, 303},
            {SC_NOT_MODIFIED, Status.NOT_MODIFIED, 304},
            {SC_USE_PROXY, Status.USE_PROXY, 305},
            {SC_TEMPORARY_REDIRECT, Status.TEMPORARY_REDIRECT, 307},
            {SC_PERMANENT_REDIRECT, Status.PERMANENT_REDIRECT, 308},
            {SC_BAD_REQUEST, Status.BAD_REQUEST, 400},
            {SC_UNAUTHORIZED, Status.UNAUTHORIZED, 401},
            {SC_PAYMENT_REQUIRED, Status.PAYMENT_REQUIRED, 402},
            {SC_FORBIDDEN, Status.FORBIDDEN, 403},
            {SC_NOT_FOUND, Status.NOT_FOUND, 404},
            {SC_METHOD_NOT_ALLOWED, Status.METHOD_NOT_ALLOWED, 405},
            {SC_NOT_ACCEPTABLE, Status.NOT_ACCEPTABLE, 406},
            {SC_PROXY_AUTHENTICATION_REQUIRED, Status.PROXY_AUTHENTICATION_REQUIRED, 407},
            {SC_REQUEST_TIMEOUT, Status.REQUEST_TIMEOUT, 408},
            {SC_CONFLICT, Status.CONFLICT, 409},
            {SC_GONE, Status.GONE, 410},
            {SC_LENGTH_REQUIRED, Status.LENGTH_REQUIRED, 411},
            {SC_PRECONDITION_FAILED, Status.PRECONDITION_FAILED, 412},
            {SC_REQUEST_ENTITY_TOO_LARGE, Status.REQUEST_ENTITY_TOO_LARGE, 413},
            {SC_REQUEST_URI_TOO_LONG, Status.REQUEST_URI_TOO_LONG, 414},
            {SC_UNSUPPORTED_MEDIA_TYPE, Status.UNSUPPORTED_MEDIA_TYPE, 415},
            {SC_REQUESTED_RANGE_NOT_SATISFIABLE, Status.REQUESTED_RANGE_NOT_SATISFIABLE, 416},
            {SC_EXPECTATION_FAILED, Status.EXPECTATION_FAILED, 417},
            {SC_INTERNAL_SERVER_ERROR, Status.INTERNAL_SERVER_ERROR, 500},
            {SC_NOT_IMPLEMENTED, Status.NOT_IMPLEMENTED, 501},
            {SC_BAD_GATEWAY, Status.BAD_GATEWAY, 502},
            {SC_SERVICE_UNAVAILABLE, Status.SERVICE_UNAVAILABLE, 503},
            {SC_GATEWAY_TIMEOUT, Status.GATEWAY_TIMEOUT, 504},
            {SC_HTTP_VERSION_NOT_SUPPORTED, Status.HTTP_VERSION_NOT_SUPPORTED, 505}
        };
    }

    @ParameterizedTest
    @MethodSource("codes")
    void servletAndRestStatusAgree(int servletCode, Status status, int expected) {
        assertEquals(expected, servletCode);
        assertEquals(expected, status.getStatusCode());
        assertSame(status, Status.fromStatusCode(servletCode));
        assertEquals(Status.Family.familyOf(expected), status.getFamily());
    }

    @Test
    void statusFamilyDoesNotRequireNamedStatus() {
        assertNull(Status.fromStatusCode(299));
        assertEquals(Status.Family.SUCCESSFUL, Status.Family.familyOf(299));
        assertEquals(Status.Family.INFORMATIONAL, Status.Family.familyOf(SC_CONTINUE));
        assertEquals(Status.Family.CLIENT_ERROR, Status.Family.familyOf(SC_UPGRADE_REQUIRED));
        assertEquals(Status.Family.OTHER, Status.Family.familyOf(600));
    }
}
