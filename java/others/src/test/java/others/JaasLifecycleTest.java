// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.IOException;
import java.nio.file.Path;
import java.security.Principal;
import java.security.Provider;
import java.security.Security;
import java.util.*;
import javax.security.auth.Subject;
import javax.security.auth.callback.*;
import javax.security.auth.login.*;
import javax.security.auth.spi.LoginModule;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;
import static javax.security.auth.login.AppConfigurationEntry.LoginModuleControlFlag.REQUIRED;
import static org.junit.jupiter.api.Assertions.*;

public class JaasLifecycleTest {
    private static final List<String> events = new ArrayList<>();
    private record User(String name) implements Principal {
        public String getName() { return name; }
    }

    public static class EntryModule implements LoginModule {
        private Subject subject;
        private CallbackHandler handler;
        private User user;

        public void initialize(Subject subject, CallbackHandler handler, Map<String, ?> shared, Map<String, ?> options) {
            InvocationEvidence.callback();
            this.subject = subject;
            this.handler = handler;
            events.add("init:" + options.get("generation"));
        }
        public boolean login() throws LoginException {
            InvocationEvidence.callback();
            events.add("login");
            if (handler == null) throw new FailedLoginException("missing handler");
            var input = new TextInputCallback("name", "guest");
            var choice = new ChoiceCallback("role", new String[]{"reader", "editor"}, 0, false);
            var confirm = new ConfirmationCallback("continue?", ConfirmationCallback.INFORMATION,
                    ConfirmationCallback.YES_NO_OPTION, ConfirmationCallback.NO);
            var secret = new PasswordCallback("test code", false);
            try {
                handler.handle(new Callback[]{input, choice, confirm, secret});
                if (confirm.getSelectedIndex() != ConfirmationCallback.YES)
                    throw new FailedLoginException("cancelled");
                user = new User(input.getText() + ":" + choice.getChoices()[choice.getSelectedIndexes()[0]]);
                return true;
            } catch (IOException | UnsupportedCallbackException e) {
                throw new LoginException(e.getMessage());
            } finally { secret.clearPassword(); }
        }
        public boolean commit() {
            InvocationEvidence.callback();
            events.add("commit");
            return subject.getPrincipals().add(user);
        }
        public boolean abort() {
            InvocationEvidence.callback();
            events.add("abort");
            user = null;
            return true;
        }
        public boolean logout() {
            InvocationEvidence.callback();
            events.add("logout");
            return subject.getPrincipals().remove(user);
        }
    }

    record Options(String app) implements Configuration.Parameters {}

    public static class Policy extends ConfigurationSpi {
        private int generation;
        private final Options options;
        public Policy(Configuration.Parameters params) {
            super();
            options = (Options) InvocationEvidence.observed(Configuration.Parameters.class, params);
        }
        protected AppConfigurationEntry[] engineGetAppConfigurationEntry(String name) {
            InvocationEvidence.callback();
            if (!name.equals(options.app())) return null;
            return new AppConfigurationEntry[]{new AppConfigurationEntry(EntryModule.class.getName(),
                    REQUIRED, Map.of("generation", generation))};
        }
        protected void engineRefresh() {
            InvocationEvidence.callback();
            generation++;
        }
    }

    static class Local extends Configuration {
        final Configuration source;
        Local(Configuration source) { super(); this.source = source; }
        public AppConfigurationEntry[] getAppConfigurationEntry(String name) {
            return source.getAppConfigurationEntry(name);
        }
        public void refresh() { source.refresh(); }
    }

    static CallbackHandler answers(int decision) {
        return callbacks -> {
            var input = (TextInputCallback) InvocationEvidence.observed(Callback.class, callbacks[0]);
            assertEquals("name", input.getPrompt());
            input.setText(input.getDefaultText());
            var role = (ChoiceCallback) callbacks[1];
            assertEquals("role", role.getPrompt());
            role.setSelectedIndex(1);
            var confirm = (ConfirmationCallback) callbacks[2];
            assertEquals("continue?", confirm.getPrompt());
            confirm.setSelectedIndex(decision);
            var code = (PasswordCallback) callbacks[3];
            assertEquals("test code", code.getPrompt());
            assertFalse(code.isEchoOn());
        };
    }

    public static void main(String[] args) throws Exception {
        var provider = new Provider("LocalPolicy", "1", "test configuration") {};
        provider.put("Configuration.Fixture", Policy.class.getName());
        Security.addProvider(provider);
        var config = new Local(Configuration.getInstance("Fixture", new Options("fixture"), provider.getName()));
        Configuration.setConfiguration(config);
        assertTrue(REQUIRED.toString().endsWith("required"));
        assertThrows(LoginException.class, () -> new LoginContext("missing", new Subject()));
        var subject = new Subject();
        var original = new User("original");
        subject.getPrincipals().add(original);
        var login = new LoginContext("fixture", subject, answers(ConfirmationCallback.YES));
        assertTrue(events.isEmpty());
        login.login();
        assertSame(subject, login.getSubject());
        assertEquals(Set.of(original, new User("guest:editor")), subject.getPrincipals());
        login.logout();
        assertEquals(Set.of(original), subject.getPrincipals());
        assertEquals(List.of("init:0", "login", "commit", "logout"), events);

        events.clear();
        config.refresh();
        var declined = new LoginContext("fixture", answers(ConfirmationCallback.NO));
        assertThrows(FailedLoginException.class, declined::login);
        assertNull(declined.getSubject());
        assertEquals(List.of("init:1", "login", "abort"), events);
        events.clear();
        var unattended = new LoginContext("fixture", subject);
        assertThrows(FailedLoginException.class, unattended::login);
        assertEquals(Set.of(original), subject.getPrincipals());
        assertEquals(List.of("init:1", "login", "abort"), events);
        System.out.println("probe complete");
    }

    @Test void refreshedPolicyAppliesToNewLoginsAndFailureAbortsWithoutCommit(@TempDir Path dir) throws Exception {
        IsolatedProbe.run(getClass(), dir, List.of(), List.of());
    }
}
