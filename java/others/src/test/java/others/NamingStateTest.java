// SPDX-License-Identifier: Apache-2.0

package others;

import java.util.Hashtable;
import javax.naming.*;
import javax.naming.directory.BasicAttribute;
import javax.naming.ldap.BasicControl;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class NamingStateTest {
    @Test
    void partialResolutionCopiesMutableNamesAndKeepsTheOriginalCause() throws Exception {
        class Failure extends NamingException {
            void verifyState() throws Exception {
                Name path = new CompositeName("a/b");
                setResolvedName(path.getPrefix(1));
                setRemainingName(path);
                setResolvedObj("item");
                var problem = new IllegalStateException("failure");
                setRootCause(problem);
                path.add("later");
                assertEquals("a", resolvedName.toString());
                assertEquals("a/b", remainingName.toString());
                assertEquals("item", resolvedObj);
                assertSame(problem, rootException);
                assertSame(problem, getCause());
                appendRemainingComponent("c");
                assertEquals("a/b/c", remainingName.toString());
            }
        }
        new Failure().verifyState();
    }

    @Test
    void linkResolutionHasIndependentNamesAndDiagnosticText() throws Exception {
        class Failure extends LinkException {
            void verifyState() throws NamingException {
                Name name = new CompositeName("sample");
                setLinkResolvedName(name);
                setLinkRemainingName(name);
                setLinkResolvedObj("destination");
                setLinkExplanation("missing");
                name.add("later");
                assertEquals("sample", linkResolvedName.toString());
                assertEquals("sample", linkRemainingName.toString());
                assertEquals("destination", linkResolvedObj);
                assertEquals("missing", linkExplanation);
                assertEquals(linkResolvedName, getLinkResolvedName());
                assertEquals(linkRemainingName, getLinkRemainingName());
                assertSame(linkResolvedObj, getLinkResolvedObj());
                assertEquals(linkExplanation, getLinkExplanation());
                assertFalse(toString().contains("destination"));
                assertTrue(toString(true).contains("destination"));
            }
        }
        new Failure().verifyState();
    }

    @Test
    void continuationClonesNamesButSharesContextAndEnvironment() throws Exception {
        class Failure extends CannotProceedException {
            void verifyState() throws Exception {
                var properties = new Hashtable<String, String>();
                var name = new CompositeName("start");
                var context = new InitialContext();
                setEnvironment(properties);
                setAltNameCtx(context);
                setAltName(name);
                setRemainingNewName(name);
                name.add("next");
                assertSame(context, altNameCtx);
                assertSame(context, getAltNameCtx());
                assertSame(properties, environment);
                assertSame(properties, getEnvironment());
                assertEquals("start", remainingNewName.toString());
                assertSame(name, altName);
                context.close();
            }
        }
        new Failure().verifyState();
    }

    @Test
    void orderedDirectoryAttributesRetainDuplicateValues() throws NamingException {
        class Names extends BasicAttribute {
            Names() { super("name", true); }
            void verifyState() throws NamingException {
                assertTrue(ordered);
                assertEquals("name", attrID);
                add("last");
                add(0, "first");
                add("last");
                assertEquals(3, values.size());
                var all = getAll();
                assertEquals("first", all.next());
                assertEquals("last", all.next());
                assertEquals("last", all.next());
                assertFalse(all.hasMore());
                all.close();
                assertEquals(hashCode(), ((BasicAttribute) clone()).hashCode());
                clear();
                assertTrue(values.isEmpty());
            }
        }
        new Names().verifyState();
    }

    @Test
    void ldapControlKeepsTheSuppliedEncoding() {
        class Control extends BasicControl {
            Control(byte[] contents) { super("1.2.3", true, contents); }
            void verifyState() {
                assertTrue(criticality);
                assertEquals("1.2.3", id);
                assertArrayEquals(new byte[]{1, 2}, value);
                assertSame(value, getEncodedValue());
            }
        }
        new Control(new byte[]{1, 2}).verifyState();
    }
}
