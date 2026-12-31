// SPDX-License-Identifier: Apache-2.0

package others;

import java.util.*;

import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

@SuppressWarnings({"unchecked", "rawtypes", "deprecation", "removal"})
class NamingScenarioTest {

    @Test
    void caseBindingToString46423() throws Exception {
        javax.naming.Binding value = new javax.naming.Binding("name","text");
        assertEquals("name: java.lang.String:text", value.toString());
    }

    @Test
    void caseCompositeNameToString46446() throws Exception {
        javax.naming.CompositeName value = new javax.naming.CompositeName("a/b/c");
        assertEquals("a/b/c", value.toString());
    }

    @Test
    void caseCompositeNameEquals46447() throws Exception {
        javax.naming.CompositeName value = new javax.naming.CompositeName("a/b/c");
        assertEquals(false, value.equals("one"));
    }

    @Test
    void caseCompositeNameClone46450() throws Exception {
        javax.naming.CompositeName value = new javax.naming.CompositeName("a/b/c");
        assertEquals("a/b/c", value.clone().toString());
    }

    @Test
    void caseCompositeNameSize46451() throws Exception {
        javax.naming.CompositeName value = new javax.naming.CompositeName("a/b/c");
        assertEquals(3, value.size());
    }

    @Test
    void caseCompositeNameIsEmpty46452() throws Exception {
        javax.naming.CompositeName value = new javax.naming.CompositeName("a/b/c");
        assertEquals(false, value.isEmpty());
    }

    @Test
    void caseCompositeNameGet46454() throws Exception {
        javax.naming.CompositeName value = new javax.naming.CompositeName("a/b/c");
        assertEquals("b", value.get(1));
    }

    @Test
    void caseCompositeNameGetSuffix46456() throws Exception {
        javax.naming.CompositeName value = new javax.naming.CompositeName("a/b/c");
        assertEquals("b/c", value.getSuffix(1).toString());
    }

    @Test
    void caseCompositeNameStartsWith46457() throws Exception {
        javax.naming.CompositeName value = new javax.naming.CompositeName("a/b/c");
        assertEquals(true, value.startsWith(new javax.naming.CompositeName("a/b/c")));
    }

    @Test
    void caseCompositeNameEndsWith46458() throws Exception {
        javax.naming.CompositeName value = new javax.naming.CompositeName("a/b/c");
        assertEquals(true, value.endsWith(new javax.naming.CompositeName("a/b/c")));
    }

    @Test
    void caseCompositeNameAddAll46459() throws Exception {
        javax.naming.CompositeName value = new javax.naming.CompositeName("a/b/c");
        assertEquals("a/b/c/a/b/c", value.addAll(new javax.naming.CompositeName("a/b/c")).toString());
    }

    @Test
    void caseCompositeNameAddAll46460() throws Exception {
        javax.naming.CompositeName value = new javax.naming.CompositeName("a/b/c");
        assertEquals("a/a/b/c/b/c", value.addAll(1, new javax.naming.CompositeName("a/b/c")).toString());
    }

    @Test
    void caseCompositeNameAdd46462() throws Exception {
        javax.naming.CompositeName value = new javax.naming.CompositeName("a/b/c");
        assertEquals("a/one/b/c", value.add(1, "one").toString());
    }

    @Test
    void caseCompositeNameRemove46463() throws Exception {
        javax.naming.CompositeName value = new javax.naming.CompositeName("a/b/c");
        assertEquals("b", value.remove(1));
    }

    @Test
    void caseCompoundNameToString46468() throws Exception {
        javax.naming.CompoundName value = new javax.naming.CompoundName("alpha",new Properties());
        assertEquals("alpha", value.toString());
    }

    @Test
    void caseCompoundNameClone46471() throws Exception {
        javax.naming.CompoundName value = new javax.naming.CompoundName("alpha",new Properties());
        assertEquals("alpha", value.clone().toString());
    }

    @Test
    void caseCompoundNameSize46473() throws Exception {
        javax.naming.CompoundName value = new javax.naming.CompoundName("alpha",new Properties());
        assertEquals(1, value.size());
    }

    @Test
    void caseCompoundNameIsEmpty46474() throws Exception {
        javax.naming.CompoundName value = new javax.naming.CompoundName("alpha",new Properties());
        assertEquals(false, value.isEmpty());
    }

    @Test
    void caseCompoundNameGet46476() throws Exception {
        javax.naming.CompoundName value = new javax.naming.CompoundName("alpha",new Properties());
        assertThrows(java.lang.ArrayIndexOutOfBoundsException.class, () -> value.get(1));
    }

    @Test
    void caseCompoundNameGetPrefix46477() throws Exception {
        javax.naming.CompoundName value = new javax.naming.CompoundName("alpha",new Properties());
        assertEquals("alpha", value.getPrefix(1).toString());
    }

    @Test
    void caseCompoundNameGetSuffix46478() throws Exception {
        javax.naming.CompoundName value = new javax.naming.CompoundName("alpha",new Properties());
        assertEquals("", value.getSuffix(1).toString());
    }

    @Test
    void caseCompoundNameStartsWith46479() throws Exception {
        javax.naming.CompoundName value = new javax.naming.CompoundName("alpha",new Properties());
        assertEquals(false, value.startsWith(new javax.naming.CompositeName("a/b/c")));
    }

    @Test
    void caseCompoundNameEndsWith46480() throws Exception {
        javax.naming.CompoundName value = new javax.naming.CompoundName("alpha",new Properties());
        assertEquals(false, value.endsWith(new javax.naming.CompositeName("a/b/c")));
    }

    @Test
    void caseCompoundNameAddAll46482() throws Exception {
        javax.naming.CompoundName value = new javax.naming.CompoundName("alpha",new Properties());
        assertThrows(javax.naming.InvalidNameException.class, () -> value.addAll(1, new javax.naming.CompositeName("a/b/c")).toString());
    }

    @Test
    void caseCompoundNameAdd46484() throws Exception {
        javax.naming.CompoundName value = new javax.naming.CompoundName("alpha",new Properties());
        assertThrows(javax.naming.InvalidNameException.class, () -> value.add(1, "one").toString());
    }

    @Test
    void caseCompoundNameRemove46485() throws Exception {
        javax.naming.CompoundName value = new javax.naming.CompoundName("alpha",new Properties());
        assertThrows(java.lang.ArrayIndexOutOfBoundsException.class, () -> value.remove(1));
    }

    @Test
    void caseNameClassPairToString46648() throws Exception {
        javax.naming.NameClassPair value = new javax.naming.NameClassPair("a","b");
        assertEquals("a: b", value.toString());
    }

    @Test
    void caseNamingExceptionInitCause46677() throws Exception {
        javax.naming.NamingException value = new javax.naming.NamingException("detail");
        assertEquals("detail", value.initCause(new IllegalArgumentException("cause")).getMessage());
    }

    @Test
    void caseNamingExceptionToString46678() throws Exception {
        javax.naming.NamingException value = new javax.naming.NamingException("detail");
        assertEquals("javax.naming.NamingException: detail", value.toString());
    }

    @Test
    void caseStringRefAddrGetContent46748() throws Exception {
        javax.naming.StringRefAddr value = new javax.naming.StringRefAddr("type","text");
        assertEquals("text", value.getContent());
    }

    @Test
    void caseAttributeGetID46757() throws Exception {
        javax.naming.directory.Attribute value = new javax.naming.directory.BasicAttribute("key","value",true);
        assertEquals("key", value.getID());
    }

    @Test
    void caseAttributeGetAttributeSyntaxDefinition46762() throws Exception {
        javax.naming.directory.Attribute value = new javax.naming.directory.BasicAttribute("key","value",true);
        assertThrows(javax.naming.OperationNotSupportedException.class, () -> value.getAttributeSyntaxDefinition());
    }

    @Test
    void caseBasicAttributeClone46793() throws Exception {
        javax.naming.directory.BasicAttribute value = new javax.naming.directory.BasicAttribute("key","value",true);
        assertEquals("key: value", value.clone().toString());
    }

    @Test
    void caseBasicAttributeEquals46794() throws Exception {
        javax.naming.directory.BasicAttribute value = new javax.naming.directory.BasicAttribute("key","value",true);
        assertEquals(false, value.equals("one"));
    }

    @Test
    void caseBasicAttributeToString46796() throws Exception {
        javax.naming.directory.BasicAttribute value = new javax.naming.directory.BasicAttribute("key","value",true);
        assertEquals("key: value", value.toString());
    }

    @Test
    void caseBasicAttributeGet46802() throws Exception {
        javax.naming.directory.BasicAttribute value = new javax.naming.directory.BasicAttribute("key","value",true);
        assertEquals("value", value.get());
    }

    @Test
    void caseBasicAttributeSize46803() throws Exception {
        javax.naming.directory.BasicAttribute value = new javax.naming.directory.BasicAttribute("key","value",true);
        assertEquals(1, value.size());
    }

    @Test
    void caseBasicAttributeGetID46804() throws Exception {
        javax.naming.directory.BasicAttribute value = new javax.naming.directory.BasicAttribute("key","value",true);
        assertEquals("key", value.getID());
    }

    @Test
    void caseBasicAttributeContains46805() throws Exception {
        javax.naming.directory.BasicAttribute value = new javax.naming.directory.BasicAttribute("key","value",true);
        assertEquals(false, value.contains("one"));
    }

    @Test
    void caseBasicAttributeAdd46806() throws Exception {
        javax.naming.directory.BasicAttribute value = new javax.naming.directory.BasicAttribute("key","value",true);
        assertEquals(true, value.add("one"));
    }

    @Test
    void caseBasicAttributeRemove46807() throws Exception {
        javax.naming.directory.BasicAttribute value = new javax.naming.directory.BasicAttribute("key","value",true);
        assertEquals(false, value.remove("one"));
    }

    @Test
    void caseBasicAttributeIsOrdered46809() throws Exception {
        javax.naming.directory.BasicAttribute value = new javax.naming.directory.BasicAttribute("key","value",true);
        assertEquals(true, value.isOrdered());
    }

    @Test
    void caseBasicAttributeGet46810() throws Exception {
        javax.naming.directory.BasicAttribute value = new javax.naming.directory.BasicAttribute("key","value",true);
        assertThrows(java.lang.ArrayIndexOutOfBoundsException.class, () -> value.get(1));
    }

    @Test
    void caseBasicAttributeRemove46811() throws Exception {
        javax.naming.directory.BasicAttribute value = new javax.naming.directory.BasicAttribute("key","value",true);
        assertThrows(java.lang.ArrayIndexOutOfBoundsException.class, () -> value.remove(1));
    }

    @Test
    void caseBasicAttributeSet46813() throws Exception {
        javax.naming.directory.BasicAttribute value = new javax.naming.directory.BasicAttribute("key","value",true);
        assertThrows(java.lang.ArrayIndexOutOfBoundsException.class, () -> value.set(1, "one"));
    }

    @Test
    void caseBasicAttributeGetAttributeSyntaxDefinition46814() throws Exception {
        javax.naming.directory.BasicAttribute value = new javax.naming.directory.BasicAttribute("key","value",true);
        assertThrows(javax.naming.OperationNotSupportedException.class, () -> value.getAttributeSyntaxDefinition());
    }

    @Test
    void caseBasicAttributeGetAttributeDefinition46815() throws Exception {
        javax.naming.directory.BasicAttribute value = new javax.naming.directory.BasicAttribute("key","value",true);
        assertThrows(javax.naming.OperationNotSupportedException.class, () -> value.getAttributeDefinition());
    }

    @Test
    void caseBasicAttributesIsCaseIgnored46822() throws Exception {
        javax.naming.directory.BasicAttributes value = new javax.naming.directory.BasicAttributes("key","value");
        assertEquals(false, value.isCaseIgnored());
    }

    @Test
    void caseBasicAttributesSize46823() throws Exception {
        javax.naming.directory.BasicAttributes value = new javax.naming.directory.BasicAttributes("key","value");
        assertEquals(1, value.size());
    }

    @Test
    void caseBasicAttributesGet46824() throws Exception {
        javax.naming.directory.BasicAttributes value = new javax.naming.directory.BasicAttributes("key","value");
        assertNull(value.get("one"));
    }

    @Test
    void caseBasicAttributesPut46827() throws Exception {
        javax.naming.directory.BasicAttributes value = new javax.naming.directory.BasicAttributes("key","value");
        assertNull(value.put("one", "one"));
    }

    @Test
    void caseBasicAttributesPut46828() throws Exception {
        javax.naming.directory.BasicAttributes value = new javax.naming.directory.BasicAttributes("key","value");
        assertEquals("key: value", value.put(new javax.naming.directory.BasicAttribute("key","value",true)).toString());
    }

    @Test
    void caseBasicAttributesRemove46829() throws Exception {
        javax.naming.directory.BasicAttributes value = new javax.naming.directory.BasicAttributes("key","value");
        assertNull(value.remove("one"));
    }

    @Test
    void caseBasicAttributesToString46830() throws Exception {
        javax.naming.directory.BasicAttributes value = new javax.naming.directory.BasicAttributes("key","value");
        assertEquals("{key=key: value}", value.toString());
    }

    @Test
    void caseBasicAttributesEquals46831() throws Exception {
        javax.naming.directory.BasicAttributes value = new javax.naming.directory.BasicAttributes("key","value");
        assertEquals(false, value.equals("one"));
    }

    @Test
    void caseModificationItemGetAttribute46911() throws Exception {
        javax.naming.directory.ModificationItem value = new javax.naming.directory.ModificationItem(1,new javax.naming.directory.BasicAttribute("key","value"));
        assertEquals("key: value", value.getAttribute().toString());
    }

    @Test
    void caseModificationItemToString46912() throws Exception {
        javax.naming.directory.ModificationItem value = new javax.naming.directory.ModificationItem(1,new javax.naming.directory.BasicAttribute("key","value"));
        assertEquals("Add attribute: key: value", value.toString());
    }

    @Test
    void caseSearchControlsSetSearchScope46931() throws Exception {
        javax.naming.directory.SearchControls value = new javax.naming.directory.SearchControls();
            value.setSearchScope(1);
        assertEquals(1, value.getSearchScope());
    }

    @Test
    void caseSearchControlsSetDerefLinkFlag46933() throws Exception {
        javax.naming.directory.SearchControls value = new javax.naming.directory.SearchControls();
            value.setDerefLinkFlag(true);
        assertEquals(true, value.getDerefLinkFlag());
    }

    @Test
    void caseSearchControlsSetReturningObjFlag46934() throws Exception {
        javax.naming.directory.SearchControls value = new javax.naming.directory.SearchControls();
            value.setReturningObjFlag(true);
        assertEquals(true, value.getReturningObjFlag());
    }

    @Test
    void caseSearchControlsSetCountLimit46935() throws Exception {
        javax.naming.directory.SearchControls value = new javax.naming.directory.SearchControls();
            value.setCountLimit(1L);
        assertEquals(1L, value.getCountLimit());
    }

    @Test
    void caseSearchControlsSetReturningAttributes46936() throws Exception {
        javax.naming.directory.SearchControls value = new javax.naming.directory.SearchControls();
            value.setReturningAttributes(new java.lang.String[]{"one", "one", "one"});
        assertEquals("[[one, one, one]]", java.util.Arrays.deepToString(new Object[]{value.getReturningAttributes()}));
    }

    @Test
    void caseSearchResultToString46944() throws Exception {
        javax.naming.directory.SearchResult value = new javax.naming.directory.SearchResult("key","text",new javax.naming.directory.BasicAttributes());
        assertEquals("key: java.lang.String:text:No attributes", value.toString());
    }

    @Test
    void caseBasicControlIsCritical46994() throws Exception {
        javax.naming.ldap.BasicControl value = new javax.naming.ldap.BasicControl("1.2.3",true,new byte[]{0,1});
        assertEquals(true, value.isCritical());
    }

    @Test
    void caseLdapNameAddAll47048() throws Exception {
        javax.naming.ldap.LdapName value = new javax.naming.ldap.LdapName("cn=sample,dc=example");
        assertThrows(javax.naming.InvalidNameException.class, () -> value.addAll(new javax.naming.CompositeName("a/b/c")).toString());
    }

    @Test
    void caseLdapNameAddAll47050() throws Exception {
        javax.naming.ldap.LdapName value = new javax.naming.ldap.LdapName("cn=sample,dc=example");
        assertThrows(javax.naming.InvalidNameException.class, () -> value.addAll(1, new javax.naming.CompositeName("a/b/c")).toString());
    }

    @Test
    void caseLdapNameAddAll47051() throws Exception {
        javax.naming.ldap.LdapName value = new javax.naming.ldap.LdapName("cn=sample,dc=example");
        assertEquals("cn=sample,dc=example", value.addAll(1, java.util.List.of()).toString());
    }

    @Test
    void caseLdapNameAdd47053() throws Exception {
        javax.naming.ldap.LdapName value = new javax.naming.ldap.LdapName("cn=sample,dc=example");
        assertEquals("cn=sample,cn=sample,dc=example", value.add(new javax.naming.ldap.Rdn("cn=sample")).toString());
    }

    @Test
    void caseRdnToString47089() throws Exception {
        javax.naming.ldap.Rdn value = new javax.naming.ldap.Rdn("cn=sample");
        assertEquals("cn=sample", value.toString());
    }

    @Test
    void caseRdnCompareTo47090() throws Exception {
        javax.naming.ldap.Rdn value = new javax.naming.ldap.Rdn("cn=sample");
        assertThrows(java.lang.ClassCastException.class, () -> value.compareTo("one"));
    }
}
