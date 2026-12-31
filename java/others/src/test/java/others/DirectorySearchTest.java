// SPDX-License-Identifier: Apache-2.0
package others;

import java.util.*;
import javax.naming.*;
import javax.naming.directory.*;
import javax.naming.spi.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

public class DirectorySearchTest {
    public static class Factory implements InitialContextFactory {
        public Context getInitialContext(Hashtable<?, ?> environment) throws NamingException {
            try {
                var type = Class.forName("com.sun.jndi.toolkit.dir.HierMemDirCtx");
                DirContext root = (DirContext) type.getConstructor(boolean.class).newInstance(true);
                DirContext people = root.createSubcontext("people", new BasicAttributes("kind", "group"));
                for (String name : List.of("rose", "iris")) {
                    var attributes = new BasicAttributes("cn", name, true);
                    attributes.put("team", name.equals("rose") ? "red" : "blue");
                    people.createSubcontext(name, attributes);
                }
                return root;
            } catch (ReflectiveOperationException e) {
                var failure = new NamingException("Cannot open in-memory directory");
                failure.setRootCause(e);
                throw failure;
            }
        }
    }

    private SearchResult only(NamingEnumeration<SearchResult> items) throws NamingException {
        try {
            assertTrue(items.hasMore());
            var result = items.next();
            assertFalse(items.hasMore());
            assertEquals("rose", result.getName());
            return result;
        } finally {
            items.close();
        }
    }

    @Test void searchByAttributesOrFilterSelectsTheSameEntryWithDifferentProjections() throws Exception {
        InitialContextFactoryBuilder builder = env -> new Factory();
        var env = new Hashtable<String, String>();
        InitialContextFactory factory = builder.createInitialContextFactory(env);
        DirContext root = assertInstanceOf(DirContext.class, factory.getInitialContext(env));
        try {
            var people = new CompositeName("people");
            var red = new BasicAttributes("team", "red");
            assertEquals("rose", only(root.search(people, red)).getAttributes().get("cn").get());
            assertEquals(2, only(root.search("people", red)).getAttributes().size());
            var projection = new String[]{"cn"};
            assertNull(only(root.search(people, red, projection)).getAttributes().get("team"));
            assertEquals(1, only(root.search("people", red, projection)).getAttributes().size());
            var controls = new SearchControls();
            controls.setReturningAttributes(new String[]{"team"});
            assertEquals("red", only(root.search("people", "(cn=ro*)", controls)).getAttributes().get("team").get());
            assertNull(only(root.search(people, "(&(team=red)(cn=rose))", controls)).getAttributes().get("cn"));
            controls.setReturningObjFlag(true);
            assertInstanceOf(DirContext.class, only(root.search(people, "(cn={0})",
                    new Object[]{"rose"}, controls)).getObject());
            assertEquals(1, only(root.search("people", "(team={0})",
                    new Object[]{"red"}, controls)).getAttributes().size());
        } finally {
            root.close();
        }
    }

    @Test void defaultFactoryLookupAndContinuationUseTheSelectedDirectory() throws Exception {
        var previous = System.setProperty(Context.INITIAL_CONTEXT_FACTORY, Factory.class.getName());
        try {
            var context = new InitialDirContext();
            try {
                var found = InitialContext.doLookup(new CompositeName("people/rose"));
                var target = assertInstanceOf(DirContext.class, found);
                assertEquals("red", target.getAttributes("").get("team").get());
                var continuation = new CannotProceedException();
                continuation.setResolvedObj(context.lookup("people"));
                continuation.setRemainingName(new CompositeName("iris"));
                DirContext next = DirectoryManager.getContinuationDirContext(continuation);
                try {
                    assertEquals("blue", next.getAttributes(continuation.getRemainingName()).get("team").get());
                } finally {
                    next.close();
                    target.close();
                }
            } finally {
                context.close();
            }
        } finally {
            if (previous == null) System.clearProperty(Context.INITIAL_CONTEXT_FACTORY);
            else System.setProperty(Context.INITIAL_CONTEXT_FACTORY, previous);
        }
    }

    @Test void attributeCloneSeparatesContainersAndSearchResultCanReplaceItsProjection() throws Exception {
        var original = new BasicAttributes("CN", "rose", true);
        original.put("team", "red");
        var clone = (BasicAttributes) original.clone();
        assertEquals(original.hashCode(), clone.hashCode());
        assertEquals(Set.of("CN", "team"), new HashSet<>(Collections.list(clone.getIDs())));
        assertEquals(Set.of(original.get("cn"), original.get("TEAM")), new HashSet<>(Collections.list(clone.getAll())));
        clone.remove("TEAM");
        assertEquals(2, original.size());
        assertEquals(1, clone.size());
        var absolute = new SearchResult("people/rose", "rose", original, false);
        var relative = new SearchResult("rose", "example.Person", "rose", original);
        absolute.setAttributes(clone);
        assertFalse(absolute.isRelative());
        assertTrue(relative.isRelative());
        assertNull(absolute.getAttributes().get("team"));
        assertEquals("red", relative.getAttributes().get("team").get());
        assertEquals("example.Person", relative.getClassName());
    }

    @Test void failedModificationRetainsOnlyUnappliedOperations() {
        var error = new AttributeModificationException("rejected");
        assertNull(error.getUnexecutedModifications());
        var change = new ModificationItem(DirContext.REMOVE_ATTRIBUTE, new BasicAttribute("team", "blue"));
        error.setUnexecutedModifications(new ModificationItem[]{change});
        assertSame(change, error.getUnexecutedModifications()[0]);
        assertTrue(error.toString().contains(change.toString()));
    }

    @Test void equivalentNamesFindTheSameBindingInHashMaps() throws Exception {
        var simple = new CompositeName("people/rose");
        var built = new CompositeName();
        built.add("people").add("rose");
        assertEquals(simple.hashCode(), built.hashCode());
        assertEquals("red", Map.of(simple, "red").get(built));
        var syntax = new Properties();
        syntax.setProperty("jndi.syntax.direction", "left_to_right");
        syntax.setProperty("jndi.syntax.separator", ".");
        syntax.setProperty("jndi.syntax.ignorecase", "true");
        var first = new CompoundName("People.Rose", syntax);
        var second = new CompoundName("people.rose", syntax);
        assertEquals(first.hashCode(), second.hashCode());
        assertEquals("red", Map.of(first, "red").get(second));
    }
}
