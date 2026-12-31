// SPDX-License-Identifier: Apache-2.0
package others;

import java.lang.reflect.Proxy;
import java.util.*;
import javax.naming.*;
import javax.naming.directory.*;
import javax.naming.event.*;
import javax.naming.ldap.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class DirectoryEventsTest {
    static class Watcher implements NamespaceChangeListener, ObjectChangeListener, UnsolicitedNotificationListener {
        final List<String> events = new ArrayList<>();
        public void objectAdded(NamingEvent event) {
            InvocationEvidence.callback();
            events.add("added:" + event.getNewBinding().getName());
        }
        public void objectRemoved(NamingEvent event) {
            InvocationEvidence.callback();
            events.add("removed:" + event.getOldBinding().getName());
        }
        public void objectRenamed(NamingEvent event) {
            InvocationEvidence.callback();
            events.add(event.getOldBinding().getName() + "->" + event.getNewBinding().getName());
        }
        public void objectChanged(NamingEvent event) {
            InvocationEvidence.callback();
            events.add("changed:" + event.getChangeInfo());
        }
        public void namingExceptionThrown(NamingExceptionEvent event) {
            InvocationEvidence.callback();
            events.add("error:" + event.getException().getMessage());
        }
        public void notificationReceived(UnsolicitedNotificationEvent event) {
            InvocationEvidence.callback();
            events.add("notice:" + event.getNotification().getID());
        }
    }

    // The local provider models one-level subscriptions to a single equality filter.
    record Subscription(String parent, String filter, NamingListener listener) {}
    private final List<Subscription> subscriptions = new ArrayList<>();
    private final EventDirContext directory = (EventDirContext) Proxy.newProxyInstance(
            getClass().getClassLoader(), new Class<?>[]{EventDirContext.class}, (proxy, method, args) -> {
                if (method.getName().equals("removeNamingListener")) {
                    subscriptions.removeIf(s -> s.listener == args[0]);
                    return null;
                }
                if (!method.getName().equals("addNamingListener")) throw new UnsupportedOperationException();
                var listener = (NamingListener) args[args.length - 1];
                String filter = null;
                if (args[1] instanceof String expression) {
                    var controls = (SearchControls) args[args.length - 2];
                    if (controls.getSearchScope() != SearchControls.ONELEVEL_SCOPE)
                        throw new OperationNotSupportedException();
                    filter = args.length == 5 ? expression.replace("{0}", ((Object[]) args[2])[0].toString()) : expression;
                } else if (!Objects.equals(EventContext.ONELEVEL_SCOPE, args[1])) {
                    throw new OperationNotSupportedException();
                }
                subscriptions.add(new Subscription(args[0].toString(), filter, listener));
                return null;
            });

    private void publish(String parent, String team, int kind, Binding current, Binding old) {
        var event = new NamingEvent(directory, kind, current, old, team);
        for (var registration : subscriptions) {
            if (registration.parent.equals(parent) && (registration.filter == null ||
                    registration.filter.equals("(team=" + team + ")"))) event.dispatch(registration.listener);
        }
    }

    @Test void listenerScopeAndFilterDetermineWhichBindingChangesAreDelivered() throws Exception {
        var all = new Watcher();
        var red = new Watcher();
        var blue = new Watcher();
        var path = new CompositeName("people");
        var controls = new SearchControls();
        EventContext basic = directory;
        basic.addNamingListener(path, EventContext.ONELEVEL_SCOPE, all);
        directory.addNamingListener(path, "(team=red)", controls, red);
        directory.addNamingListener("people", "(team={0})", new Object[]{"blue"}, controls, blue);
        directory.addNamingListener("elsewhere", "(team=blue)", controls, red);
        directory.addNamingListener(path, "(team={0})", new Object[]{"green"}, controls, blue);
        var first = new Binding("a", "example.Person", "Alice");
        var second = new Binding("b", "example.Person", first.getObject());
        publish("people", "red", NamingEvent.OBJECT_ADDED, first, null);
        publish("people", "red", NamingEvent.OBJECT_RENAMED, second, first);
        publish("people", "blue", NamingEvent.OBJECT_CHANGED, second, second);
        directory.removeNamingListener(blue);
        publish("people", "blue", NamingEvent.OBJECT_REMOVED, null, second);
        assertEquals(List.of("added:a", "a->b", "changed:blue", "removed:b"), all.events);
        assertEquals(List.of("added:a", "a->b"), red.events);
        assertEquals(List.of("changed:blue"), blue.events);
    }

    static class AccessDenied extends NamingSecurityException {
        AccessDenied() { super(); }
        AccessDenied(String message) { super(message); }
    }

    @Test void exceptionAndDisconnectCallbacksCarryDistinctPayloads() {
        var watcher = new Watcher();
        var issue = new AccessDenied("not authorized");
        var event = new NamingExceptionEvent(directory, issue);
        event.dispatch(watcher);
        UnsolicitedNotification message = new UnsolicitedNotification() {
            public String getID() { return "1.3.6.1.4.1.1466.20036"; }
            public byte[] getEncodedValue() { return null; }
            public String[] getReferrals() { return null; }
            public NamingException getException() { return issue; }
            public Control[] getControls() { return null; }
        };
        var disconnect = new UnsolicitedNotificationEvent(directory, message);
        disconnect.dispatch(watcher);
        assertSame(issue, disconnect.getNotification().getException());
        assertEquals(List.of("error:not authorized", "notice:1.3.6.1.4.1.1466.20036"), watcher.events);
        var wrapped = new AccessDenied();
        wrapped.setRootCause(issue);
        assertSame(issue, wrapped.getCause());
    }
}
