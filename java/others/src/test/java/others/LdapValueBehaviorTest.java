// SPDX-License-Identifier: Apache-2.0
package others;

import java.util.*;
import javax.naming.*;
import javax.naming.ldap.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class LdapValueBehaviorTest {
    @Test void startTlsResponseChecksIdentifierBeforeCreatingProvider() throws Exception {
        var request = new StartTlsRequest();
        assertEquals("1.3.6.1.4.1.1466.20037", request.getID());
        assertNull(request.getEncodedValue());
        assertThrows(ConfigurationException.class, () -> request.createExtendedResponse("1.2.3", null, 0, 0));
        var response = (StartTlsResponse) request.createExtendedResponse(request.getID(), null, 0, 0);
        try {
            assertEquals(request.getID(), response.getID());
            assertNull(response.getEncodedValue());
            ExtendedResponse generic = response;
            assertEquals(request.getID(), generic.getID());
            assertNull(generic.getEncodedValue());
        } finally {
            response.close();
        }
    }

    @Test void sortingAndReferralControlsKeepOrderingAndCriticality() throws Exception {
        var byName = new SortKey("cn", false, "2.5.13.3");
        assertEquals("cn", byName.getAttributeID());
        assertFalse(byName.isAscending());
        assertEquals("2.5.13.3", byName.getMatchingRuleID());
        var ascending = new SortControl("cn", false);
        var descending = new SortControl(new SortKey[]{byName}, true);
        assertTrue(descending.isCritical());
        assertFalse(Arrays.equals(ascending.getEncodedValue(), descending.getEncodedValue()));
        var referral = new ManageReferralControl(false);
        assertFalse(referral.isCritical());
        assertNull(referral.getEncodedValue());
    }

    @Test void equivalentMultivaluedRdnsSurviveMapLookup() throws Exception {
        var first = new Rdn("cn=Alice+uid=12");
        var second = new Rdn("UID=12+CN=alice");
        assertEquals(first, second);
        assertEquals(first.hashCode(), second.hashCode());
        assertEquals("local", Map.of(first, "local").get(second));
    }

    @Test void notificationDispatchPreservesFailureAndControlData() throws Exception {
        var cause = new ServiceUnavailableException("offline");
        var control = new ManageReferralControl(true);
        UnsolicitedNotification notice = new UnsolicitedNotification() {
            public String getID() { return "1.2.3"; }
            public byte[] getEncodedValue() { return null; }
            public String[] getReferrals() { return new String[]{"ldap://example.invalid"}; }
            public NamingException getException() { return cause; }
            public Control[] getControls() { return new Control[]{control}; }
        };
        var event = new UnsolicitedNotificationEvent(this, notice);
        var delivered = new ArrayList<UnsolicitedNotificationEvent>();
        var listener = new UnsolicitedNotificationListener() {
            public void notificationReceived(UnsolicitedNotificationEvent received) { delivered.add(received); }
            public void namingExceptionThrown(javax.naming.event.NamingExceptionEvent error) { fail(error.getException()); }
        };
        event.dispatch(listener);
        assertEquals(List.of(event), delivered);
        var result = delivered.getFirst().getNotification();
        assertSame(cause, result.getException());
        assertArrayEquals(new String[]{"ldap://example.invalid"}, result.getReferrals());
        HasControls controls = result;
        assertSame(control, controls.getControls()[0]);
    }
}
