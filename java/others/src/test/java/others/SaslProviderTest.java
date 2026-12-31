// SPDX-License-Identifier: Apache-2.0
package others;

import java.util.*;
import javax.security.auth.callback.*;
import javax.security.sasl.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class SaslProviderTest {
    @Test void realmSelectionAndAuthorizationAreSeparateDecisions() throws Exception {
        var realm = new RealmCallback("realm");
        var self = new AuthorizeCallback("reader", "reader");
        var other = new AuthorizeCallback("reader", "editor");
        assertFalse(self.isAuthorized());
        CallbackHandler handler = callbacks -> {
            for (var callback : callbacks) {
                if (callback instanceof RealmCallback selection) selection.setText("example.invalid");
                else if (callback instanceof AuthorizeCallback request)
                    request.setAuthorized(request.getAuthenticationID().equals(request.getAuthorizationID()));
                else throw new UnsupportedCallbackException(callback);
            }
        };
        handler.handle(new Callback[]{realm, self, other});
        assertEquals("example.invalid", realm.getText());
        assertTrue(self.isAuthorized());
        assertEquals("reader", self.getAuthorizedID());
        assertFalse(other.isAuthorized());
        assertNull(other.getAuthorizedID());
    }

    @Test void factoriesRejectMissingHandlersAndProtectDataBeforeNegotiation() throws Exception {
        String mechanism = "DIGEST-MD5";
        var properties = Map.of(Sasl.QOP, "auth-int");
        var servers = Collections.list(Sasl.getSaslServerFactories());
        var clients = Collections.list(Sasl.getSaslClientFactories());
        SaslServerFactory accept = servers.stream()
                .filter(f -> Arrays.asList(f.getMechanismNames(properties)).contains(mechanism))
                .findFirst().orElseThrow();
        SaslClientFactory connect = clients.stream()
                .filter(f -> Arrays.asList(f.getMechanismNames(properties)).contains(mechanism))
                .findFirst().orElseThrow();
        var error = assertThrows(SaslException.class,
                () -> accept.createSaslServer(mechanism, "fixture", "localhost", properties, null));
        assertTrue(error.toString().contains(error.getMessage()));
        CallbackHandler unused = callbacks -> fail("no exchange expected");
        assertNull(accept.createSaslServer("absent", "fixture", "localhost", properties, unused));
        SaslClient client = connect.createSaslClient(new String[]{"absent", mechanism}, null, "fixture",
                "localhost", properties, unused);
        SaslServer server = accept.createSaslServer(mechanism, "fixture", "localhost", properties, unused);
        try {
            assertEquals(mechanism, client.getMechanismName());
            assertEquals(mechanism, server.getMechanismName());
            byte[] bytes = {1, 2};
            assertThrows(IllegalStateException.class, () -> client.unwrap(bytes, 0, 2));
            assertThrows(IllegalStateException.class, () -> server.unwrap(bytes, 0, 2));
            assertThrows(IllegalStateException.class, () -> server.wrap(bytes, 0, 2));
            assertFalse(client.isComplete());
            assertFalse(server.isComplete());
        } finally {
            server.dispose();
            client.dispose();
        }
    }
}
