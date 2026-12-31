// SPDX-License-Identifier: Apache-2.0
package others;

import jakarta.el.*;
import jakarta.servlet.jsp.*;
import jakarta.servlet.jsp.el.*;
import jakarta.servlet.jsp.jstl.core.*;
import jakarta.servlet.jsp.tagext.*;
import java.io.*;
import java.util.*;
import org.glassfish.wasp.runtime.BodyContentImpl;
import org.glassfish.wasp.runtime.JspFactoryImpl;
import jakarta.servlet.*;
import jakarta.servlet.http.HttpServletRequest;
import jakarta.servlet.http.HttpSession;
import java.lang.reflect.Proxy;
import org.junit.jupiter.api.AfterEach;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class JspTagBehaviorTest {
    private final JspFactory factory = new JspFactoryImpl();
    private PageContext page;

    private <T> T stub(Class<T> type, String method, Object result) {
        return type.cast(Proxy.newProxyInstance(getClass().getClassLoader(), new Class<?>[]{type},
                (proxy, call, args) -> switch (call.getName()) {
                    case "hashCode" -> System.identityHashCode(proxy);
                    case "equals" -> proxy == args[0];
                    case "getAttributeNames" -> Collections.emptyEnumeration();
                    default -> call.getName().equals(method) ? result : null;
                }));
    }

    private PageContext page() {
        var application = stub(ServletContext.class, "getContextPath", "/");
        var config = stub(ServletConfig.class, "getServletContext", application);
        var servlet = stub(Servlet.class, "getServletConfig", config);
        var session = stub(HttpSession.class, "getAttribute", null);
        var request = stub(HttpServletRequest.class, "getSession", session);
        var response = stub(ServletResponse.class, "getWriter", new PrintWriter(new StringWriter()));
        page = factory.getPageContext(servlet, request, response, null, true, 1024, true);
        return assertInstanceOf(PageContext.class, page);
    }

    @AfterEach void releasePage() {
        if (page != null) factory.releasePageContext(page);
    }

    private static class EveryOther extends LoopTagSupport {
        private Iterator<String> entries;
        EveryOther() {
            super();
            begin = 1;
            end = 4;
            step = 2;
            beginSpecified = endSpecified = stepSpecified = true;
        }
        protected void prepare() { InvocationEvidence.callback(); entries = List.of("A", "B", "C", "D", "E").iterator(); }
        protected boolean hasNext() { InvocationEvidence.callback(); return entries.hasNext(); }
        protected Object next() { InvocationEvidence.callback(); return entries.next(); }
        void verifyNames() {
            assertEquals("item", itemId);
            assertEquals("status", statusId);
            assertNull(deferredExpression);
        }
    }

    @Test void loopExposesIndexAndRemovesPageVariablesOnExit() throws Throwable {
        var page = page();
        var loop = new EveryOther();
        loop.setVar("item");
        loop.setVarStatus("status");
        loop.verifyNames();
        IterationTag tag = loop;
        tag.setPageContext(page);
        Tag parent = new TagSupport();
        tag.setParent(parent);
        assertSame(parent, tag.getParent());
        TryCatchFinally lifecycle = loop;
        try {
            assertEquals(Tag.EVAL_BODY_INCLUDE, tag.doStartTag());
            assertEquals("B", loop.getCurrent());
            assertEquals("B", page.getAttribute("item"));
            assertSame(loop.getLoopStatus(), page.getAttribute("status"));
            assertEquals(1, loop.getLoopStatus().getIndex());
            assertTrue(loop.getLoopStatus().isFirst());
            assertEquals(IterationTag.EVAL_BODY_AGAIN, tag.doAfterBody());
            assertEquals("D", page.getAttribute("item"));
            assertEquals(3, loop.getLoopStatus().getIndex());
            assertTrue(loop.getLoopStatus().isLast());
            assertEquals(Tag.SKIP_BODY, tag.doAfterBody());
            assertEquals(Tag.EVAL_PAGE, tag.doEndTag());
            var failure = new IOException("body failed");
            assertSame(failure, assertThrows(IOException.class, () -> lifecycle.doCatch(failure)));
        } finally {
            lifecycle.doFinally();
            tag.release();
        }
        assertNull(page.getAttribute("item"));
        assertNull(page.getAttribute("status"));
        assertNull(tag.getParent());
    }

    @Test void bufferedBodyKeepsPrimitiveFormattingAndLineBoundaries() throws Exception {
        BodyContent body = new BodyContentImpl(null);
        BodyTag tag = new BodyTagSupport();
        tag.setBodyContent(body);
        tag.doInitBody();
        JspWriter writer = body;
        writer.print('a');
        writer.print(4L);
        writer.print(1.25f);
        writer.print(2.5d);
        writer.newLine();
        writer.println('b');
        writer.println(10L);
        writer.println(3.5f);
        writer.println(0.25d);
        writer.println((Object) null);
        writer.println(new char[]{'x', 'y'});
        writer.println();
        var text = new StringWriter();
        body.writeOut(text);
        assertEquals(String.join(System.lineSeparator(), "a41.252.5", "b", "10", "3.5", "0.25", "null", "xy", "", ""),
                text.toString());
        body.clearBody();
        assertEquals("", body.getString());
        assertEquals(Tag.SKIP_BODY, tag.doAfterBody());
    }

    @Test void simpleTagInvokesBodyAndAdapterRejectsClassicLifecycle() throws Exception {
        var page = page();
        var text = new StringWriter();
        SimpleTag tag = new SimpleTagSupport() {
            @Override public void doTag() throws JspException, IOException {
                super.doTag();
                assertSame(page, getJspContext());
                getJspBody().invoke(text);
            }
        };
        Tag parent = new TagSupport();
        tag.setParent(parent);
        tag.setJspContext(page);
        tag.setJspBody(new JspFragment() {
            public JspContext getJspContext() { return page; }
            public void invoke(Writer out) throws IOException { out.write("body"); }
        });
        assertSame(parent, tag.getParent());
        tag.doTag();
        assertEquals("body", text.toString());
        var adapter = new TagAdapter(tag);
        assertSame(parent, InvocationEvidence.observed(JspTag.class, adapter.getParent()));
        assertThrows(UnsupportedOperationException.class, adapter::doEndTag);
        assertThrows(UnsupportedOperationException.class, () -> adapter.setParent(parent));
        assertThrows(UnsupportedOperationException.class, () -> adapter.setPageContext(page));
    }

    @Test void iteratedValuesIgnoreUpdatesWhileIndexedValuesWriteThrough() {
        var factory = ExpressionFactory.newInstance();
        var context = new StandardELContext(factory);
        var data = new ArrayList<>(List.of("red", "green", "blue"));
        var source = factory.createValueExpression(data, List.class);
        var sequence = new IteratedExpression(source, ",");
        assertEquals("blue", sequence.getItem(context, 2));
        var iterated = new IteratedValueExpression(sequence, 1);
        assertEquals("green", iterated.getValue(context));
        assertTrue(iterated.isReadOnly(context));
        iterated.setValue(context, "ignored");
        assertEquals("green", data.get(1));
        assertNull(iterated.getType(context));
        assertEquals(Object.class, iterated.getExpectedType());
        assertEquals(source.getExpressionString(), iterated.getExpressionString());
        assertTrue(iterated.equals(source));
        assertEquals(source.hashCode(), iterated.hashCode());
        assertFalse(iterated.isLiteralText());
        var indexed = new IndexedValueExpression(source, 1);
        assertEquals(Object.class, indexed.getExpectedType());
        assertEquals(source.getExpressionString(), indexed.getExpressionString());
        assertTrue(indexed.equals(source));
        assertEquals(source.hashCode(), indexed.hashCode());
        assertFalse(indexed.isLiteralText());
        indexed.setValue(context, "lime");
        assertEquals("lime", data.get(1));
    }

    // A tag file has its own page scope, but shares wider scopes with the invoking page.
    static class TagScope extends JspContext {
        final JspContext parent;
        final Map<String, Object> local = new LinkedHashMap<>();
        TagScope(JspContext parent) { super(); this.parent = parent; }
        public void setAttribute(String name, Object value) {
            if (value == null) local.remove(name);
            else local.put(name, value);
        }
        public void setAttribute(String name, Object value, int scope) {
            if (scope == PageContext.PAGE_SCOPE) setAttribute(name, value);
            else parent.setAttribute(name, value, scope);
        }
        public Object getAttribute(String name) { return local.get(name); }
        public Object getAttribute(String name, int scope) {
            return scope == PageContext.PAGE_SCOPE ? local.get(name) : parent.getAttribute(name, scope);
        }
        public Object findAttribute(String name) {
            int scope = getAttributesScope(name);
            return scope == 0 ? null : getAttribute(name, scope);
        }
        public void removeAttribute(String name) {
            for (int i = PageContext.PAGE_SCOPE; i <= PageContext.APPLICATION_SCOPE; i++) removeAttribute(name, i);
        }
        public void removeAttribute(String name, int scope) {
            if (scope == PageContext.PAGE_SCOPE) local.remove(name);
            else parent.removeAttribute(name, scope);
        }
        public int getAttributesScope(String name) {
            for (int i = PageContext.PAGE_SCOPE; i <= PageContext.APPLICATION_SCOPE; i++)
                if (getAttribute(name, i) != null) return i;
            return 0;
        }
        public Enumeration<String> getAttributeNamesInScope(int scope) {
            return scope == PageContext.PAGE_SCOPE ? Collections.enumeration(local.keySet())
                    : parent.getAttributeNamesInScope(scope);
        }
        public JspWriter getOut() { return parent.getOut(); }
        public ELContext getELContext() { return parent.getELContext(); }
    }

    static class View extends PageContext {
        final TagScope scope;
        View(PageContext page) { super(); scope = new TagScope(page); }
        public void initialize(Servlet page, ServletRequest req, ServletResponse resp, String error,
                               boolean session, int size, boolean flush) { throw new UnsupportedOperationException(); }
        public void release() { scope.local.clear(); }
        public HttpSession getSession() { return origin().getSession(); }
        public Object getPage() { return origin().getPage(); }
        public ServletRequest getRequest() { return origin().getRequest(); }
        public ServletResponse getResponse() { return origin().getResponse(); }
        public Exception getException() { return origin().getException(); }
        public ServletConfig getServletConfig() { return origin().getServletConfig(); }
        public ServletContext getServletContext() { return origin().getServletContext(); }
        private PageContext origin() { return (PageContext) scope.parent; }
        public void forward(String path) throws ServletException, IOException { origin().forward(path); }
        public void include(String path) throws ServletException, IOException { origin().include(path); }
        public void include(String path, boolean flush) throws ServletException, IOException { origin().include(path, flush); }
        public void handlePageException(Exception e) throws ServletException, IOException { origin().handlePageException(e); }
        public void handlePageException(Throwable e) throws ServletException, IOException { origin().handlePageException(e); }
        public void setAttribute(String key, Object value) { scope.setAttribute(key, value); }
        public void setAttribute(String key, Object value, int s) { scope.setAttribute(key, value, s); }
        public Object getAttribute(String key) { return scope.getAttribute(key); }
        public Object getAttribute(String key, int s) { return scope.getAttribute(key, s); }
        public Object findAttribute(String key) { return scope.findAttribute(key); }
        public void removeAttribute(String key) { scope.removeAttribute(key); }
        public void removeAttribute(String key, int s) { scope.removeAttribute(key, s); }
        public int getAttributesScope(String key) { return scope.getAttributesScope(key); }
        public Enumeration<String> getAttributeNamesInScope(int s) { return scope.getAttributeNamesInScope(s); }
        public JspWriter getOut() { return scope.getOut(); }
        public ELContext getELContext() { return scope.getELContext(); }
    }

    @Test void nestedTagPageCanOverrideAndReleaseItsOwnLocaleWithoutChangingTheParent() {
        var outside = page();
        Config.set(outside, Config.FMT_LOCALE, Locale.JAPAN, PageContext.PAGE_SCOPE);
        var nested = new View(outside);
        Config.set(nested, Config.FMT_LOCALE, Locale.FRANCE, PageContext.PAGE_SCOPE);
        var context = new StandardELContext(ExpressionFactory.newInstance());
        context.putContext(JspContext.class, nested);
        var resolver = new ScopedAttributeELResolver();
        nested.setAttribute("quantity", 2);
        resolver.setValue(context, null, "quantity", 9);
        assertEquals(9, nested.getAttribute("quantity"));
        assertNull(outside.getAttribute("quantity"));
        assertEquals(Locale.FRANCE, Config.find(nested, Config.FMT_LOCALE));
        nested.release();
        assertNull(Config.get(nested, Config.FMT_LOCALE, PageContext.PAGE_SCOPE));
        assertEquals(Locale.JAPAN, Config.find(outside, Config.FMT_LOCALE));
    }

    @Test void pageScopeWritesAreVisibleToExpressionResolvers() {
        JspContext jsp = page();
        assertNull(page.getException());
        var context = new StandardELContext(ExpressionFactory.newInstance());
        context.putContext(JspContext.class, jsp);
        var scoped = new ScopedAttributeELResolver();
        assertNull(jsp.getAttribute("amount", PageContext.SESSION_SCOPE));
        jsp.setAttribute("amount", 7, PageContext.PAGE_SCOPE);
        scoped.setValue(context, null, "amount", 19);
        assertTrue(Collections.list(jsp.getAttributeNamesInScope(PageContext.PAGE_SCOPE)).contains("amount"));
        assertEquals(19, jsp.getAttribute("amount"));
        assertFalse(scoped.isReadOnly(context, null, "amount"));
        assertEquals(Object.class, scoped.getType(context, null, "amount"));
        assertEquals(String.class, scoped.getCommonPropertyType(context, null));
        var implicit = new ImplicitObjectELResolver();
        assertTrue(implicit.isReadOnly(context, null, "pageScope"));
        assertNull(implicit.getType(context, null, "pageScope"));
        assertEquals(String.class, implicit.getCommonPropertyType(context, null));
        assertThrows(PropertyNotWritableException.class,
                () -> implicit.setValue(context, null, "pageScope", Map.of()));
        assertEquals(19, ((Map<?, ?>) implicit.getValue(context, null, "pageScope")).get("amount"));
    }

    @Test void importResolvesStaticFieldButLeavesUnknownNameToFallback() {
        var context = new StandardELContext(ExpressionFactory.newInstance());
        context.getImportHandler().importStatic("java.lang.Integer.MAX_VALUE");
        var imports = new ImportELResolver();
        assertEquals(Integer.MAX_VALUE, imports.getValue(context, null, "MAX_VALUE"));
        assertTrue(context.isPropertyResolved());
        context.setPropertyResolved(false);
        assertNull(imports.getValue(context, null, "unknownName"));
        assertNull(imports.getType(context, null, "unknownName"));
        assertFalse(imports.isReadOnly(context, null, "unknownName"));
        imports.setValue(context, null, "unknownName", 2);
        assertNull(imports.getCommonPropertyType(context, null));
        assertFalse(context.isPropertyResolved());
        var fallback = new NotFoundELResolver();
        assertNull(fallback.getValue(context, null, "unknownName"));
        assertTrue(context.isPropertyResolved());
        assertNull(fallback.getType(context, null, "unknownName"));
        assertFalse(fallback.isReadOnly(context, null, "unknownName"));
        fallback.setValue(context, null, "unknownName", 2);
        assertNull(fallback.getCommonPropertyType(context, null));
    }

    @Test void conditionalTagPublishesTheResultAndClearsItsStateOnRelease() throws Exception {
        class Gate extends ConditionalTagSupport {
            boolean allow;
            Gate() { super(); }
            protected boolean condition() { InvocationEvidence.callback(); return allow; }
        }
        var context = page();
        var gate = new Gate();
        gate.setPageContext(context);
        gate.setVar("visible");
        gate.setScope("page");
        assertEquals(Tag.SKIP_BODY, gate.doStartTag());
        assertEquals(false, context.getAttribute("visible"));
        gate.allow = true;
        assertEquals(Tag.EVAL_BODY_INCLUDE, gate.doStartTag());
        assertEquals(true, context.getAttribute("visible"));
        gate.release();
        gate.setPageContext(context);
        gate.allow = false;
        assertEquals(Tag.SKIP_BODY, gate.doStartTag());
        assertEquals(true, context.getAttribute("visible"));
    }

    @Test void localizedMessageUsesTheBundleAndFallsBackToItsKey() {
        var context = page();
        var empty = new jakarta.servlet.jsp.jstl.fmt.LocalizationContext();
        assertNull(empty.getResourceBundle());
        assertNull(empty.getLocale());
        var bundle = new ListResourceBundle() {
            public Object[][] getContents() { return new Object[][]{{"welcome", "Hello {0}"}}; }
        };
        var local = new jakarta.servlet.jsp.jstl.fmt.LocalizationContext(bundle);
        assertSame(bundle, local.getResourceBundle());
        assertEquals(bundle.getLocale(), local.getLocale());
        Config.set(context, Config.FMT_LOCALIZATION_CONTEXT, local, PageContext.PAGE_SCOPE);
        assertEquals("Hello Ada", jakarta.servlet.jsp.jstl.fmt.LocaleSupport.getLocalizedMessage(
                context, "welcome", new Object[]{"Ada"}));
        assertEquals("???missing???", jakarta.servlet.jsp.jstl.fmt.LocaleSupport.getLocalizedMessage(context, "missing"));
    }

    @Test void parameterizedSelectBindsValuesInInsertionOrderAndExposesTheResult() throws Exception {
        var context = page();
        var database = new org.h2.jdbcx.JdbcDataSource();
        database.setURL("jdbc:h2:mem:");
        var query = new org.glassfish.wasp.taglibs.standard.tag.rt.sql.QueryTag();
        query.setPageContext(context);
        query.setDataSource(database);
        query.setVar("rows");
        query.setSql("SELECT CAST(? AS INTEGER) - CAST(? AS INTEGER) AS DIFF");
        try {
            query.doStartTag();
            jakarta.servlet.jsp.jstl.sql.SQLExecutionTag parameters = query;
            parameters.addSQLParameter(23);
            parameters.addSQLParameter(5);
            assertEquals(Tag.EVAL_PAGE, query.doEndTag());
            var table = (jakarta.servlet.jsp.jstl.sql.Result) context.getAttribute("rows");
            assertEquals(1, table.getRowCount());
            assertEquals(18, table.getRows()[0].get("DIFF"));
        } finally {
            query.doFinally();
            query.release();
        }
    }

    @Test void pageContextCanBeReinitializedForAnIndependentRequest() throws Exception {
        var application = stub(ServletContext.class, "getContextPath", "/");
        var config = stub(ServletConfig.class, "getServletContext", application);
        var servlet = stub(Servlet.class, "getServletConfig", config);
        var request = stub(HttpServletRequest.class, "getSession", null);
        var response = stub(ServletResponse.class, "getWriter", new PrintWriter(new StringWriter()));
        PageContext current = factory.getPageContext(servlet, request, response, null, false, 512, true);
        current.setAttribute("cached", 3);
        current.release();
        current.initialize(servlet, request, response, null, false, 512, true);
        try {
            assertNull(current.getAttribute("cached"));
            Exception failure = new IOException("page");
            assertSame(failure, assertThrows(IOException.class, () -> current.handlePageException(failure)));
        } finally { factory.releasePageContext(current); }
    }

    @Test void classicTagReleaseDropsParentAndNamedValues() throws Exception {
        var tag = new TagSupport();
        tag.setParent(new TagSupport());
        tag.setValue("entry", 5);
        assertEquals(5, tag.getValue("entry"));
        assertEquals(Tag.SKIP_BODY, tag.doAfterBody());
        assertEquals(Tag.EVAL_PAGE, tag.doEndTag());
        tag.release();
        assertNull(tag.getParent());
        assertNull(tag.getValue("entry"));
    }

    @Test void reusingSimpleTagRedirectsBodyOutputToTheCurrentContext() throws Exception {
        class Echo extends SimpleTagSupport {
            @Override public void doTag() throws JspException, IOException {
                getJspBody().invoke(getJspContext().getOut());
            }
        }
        var tag = new Echo();
        var current = page();
        class Body extends JspFragment {
            Body() { super(); }
            public JspContext getJspContext() { return current; }
            public void invoke(Writer destination) throws IOException { destination.write("content"); }
        }
        tag.setJspBody(new Body());
        tag.setJspContext(current);
        BodyContent first = current.pushBody();
        try {
            tag.doTag();
            BodyContent second = current.pushBody();
            try {
                tag.doTag();
                assertEquals("content", second.getString());
                assertEquals("content", first.getString());
            } finally { current.popBody(); }
        } finally { current.popBody(); }
    }

    @Test void deferredExpressionsRetainTheirSourceAcrossDifferentPositions() throws Exception {
        var factory = ExpressionFactory.newInstance();
        var context = new StandardELContext(factory);
        var data = new ArrayList<>(List.of("one", "two", "three"));
        var list = factory.createValueExpression(data, List.class);
        var last = new IndexedValueExpression(list, 2);
        assertSame(list, InvocationEvidence.readField(last, "orig"));
        last.setValue(context, "updated");
        int position = (Integer) InvocationEvidence.readField(last, "i");
        assertEquals(2, position);
        assertEquals("updated", data.get(position));
        assertEquals("two", data.get(1));

        var input = factory.createValueExpression("A;B|C", String.class);
        var sequence = new IteratedExpression(input, ";|");
        assertSame(input, InvocationEvidence.readField(sequence, "orig"));
        assertEquals(";|", InvocationEvidence.readField(sequence, "delims"));
        var middle = new IteratedValueExpression(sequence, 1);
        assertSame(sequence, InvocationEvidence.readField(middle, "iteratedExpression"));
        assertEquals(1, InvocationEvidence.readField(middle, "i"));
        assertEquals("B", middle.getValue(context));
        assertEquals("C", sequence.getItem(context, 2));
        assertEquals("A", sequence.getItem(context, 0));
    }

    @Test void importedTagLibrariesKeepEachPrefixBoundToItsOwnUri() {
        class Library extends TagLibraryInfo {
            private final TagLibraryInfo[] imports;
            Library(String alias, String location, TagLibraryInfo... imports) {
                super(alias, location);
                this.imports = imports.clone();
            }
            public TagLibraryInfo[] getTagLibraryInfos() { return imports.clone(); }
            String expand(String name) {
                if (!name.startsWith(prefix + ":")) throw new IllegalArgumentException(name);
                return uri + "#" + name.substring(prefix.length() + 1);
            }
        }
        var items = new Library("items", "urn:items");
        var people = new Library("p", "urn:people");
        TagLibraryInfo local = new Library("app", "urn:app", items, people);
        var libraries = local.getTagLibraryInfos();
        assertEquals("urn:items#list", ((Library) libraries[0]).expand("items:list"));
        assertEquals("urn:people#list", ((Library) libraries[1]).expand("p:list"));
        assertThrows(IllegalArgumentException.class, () -> items.expand("p:list"));
        libraries[0] = people;
        assertSame(items, local.getTagLibraryInfos()[0]);
        assertEquals(items.getURI() + "#list", items.expand(items.getPrefixString() + ":list"));
    }

    @Test void dynamicAttributesAndJspIdDetermineRenderedOutput() throws Exception {
        class Badge extends SimpleTagSupport implements DynamicAttributes, JspIdConsumer {
            String id;
            final Map<String, Object> labels = new LinkedHashMap<>();
            public void setJspId(String value) { id = value; }
            public void setDynamicAttribute(String uri, String name, Object value) throws JspException {
                if (uri != null) throw new JspException("unsupported namespace");
                labels.put(name, value);
            }
            public void doTag() throws IOException { getJspContext().getOut().print(id + labels); }
        }
        var badge = new Badge();
        var context = page();
        badge.setJspContext(context);
        JspIdConsumer identity = badge;
        DynamicAttributes attributes = badge;
        identity.setJspId("tag-8");
        attributes.setDynamicAttribute(null, "label", "item");
        attributes.setDynamicAttribute(null, "count", 3);
        assertThrows(JspException.class, () -> attributes.setDynamicAttribute("other", "count", 9));
        BodyContent output = context.pushBody();
        try {
            badge.doTag();
            assertEquals("tag-8{label=item, count=3}", output.getString());
        } finally {
            context.popBody();
        }
    }

    @Test void pageLifecycleSurroundsService() throws Exception {
        var events = new ArrayList<String>();
        class Page extends org.glassfish.wasp.runtime.HttpJspBase {
            public void jspInit() { events.add("init"); }
            public void _jspService(HttpServletRequest request, jakarta.servlet.http.HttpServletResponse response) {
                events.add(request.getMethod());
            }
            public void jspDestroy() { events.add("destroy"); }
        }
        var servlet = new Page();
        JspPage lifecycle = servlet;
        lifecycle.jspInit();
        try {
            servlet.service(stub(HttpServletRequest.class, "getMethod", "GET"),
                    stub(jakarta.servlet.http.HttpServletResponse.class, "", null));
        } finally {
            lifecycle.jspDestroy();
        }
        assertEquals(List.of("init", "GET", "destroy"), events);
    }

    @Test void trackingFactoryReleasesEachPageOnceAndReportsTheProviderVersion() {
        class Version extends JspEngineInfo {
            final String value;
            Version(String value) { super(); this.value = value; }
            public String getSpecificationVersion() { return value; }
        }
        class Tracking extends JspFactory {
            final Set<PageContext> active = Collections.newSetFromMap(new IdentityHashMap<>());
            Tracking() { super(); }
            public PageContext getPageContext(Servlet servlet, ServletRequest request,
                    ServletResponse response, String error, boolean session, int size, boolean flush) {
                var current = factory.getPageContext(servlet, request, response, error, session, size, flush);
                if (current != null) active.add(current);
                return current;
            }
            public void releasePageContext(PageContext current) {
                if (!active.remove(current)) throw new IllegalStateException("not active");
                factory.releasePageContext(current);
            }
            public JspEngineInfo getEngineInfo() {
                return new Version(factory.getEngineInfo().getSpecificationVersion());
            }
            public JspApplicationContext getJspApplicationContext(ServletContext context) {
                return factory.getJspApplicationContext(context);
            }
        }
        var pages = new Tracking();
        var application = stub(ServletContext.class, "getContextPath", "/");
        var config = stub(ServletConfig.class, "getServletContext", application);
        var servlet = stub(Servlet.class, "getServletConfig", config);
        var request = stub(HttpServletRequest.class, "getMethod", "GET");
        var response = stub(ServletResponse.class, "getWriter", new PrintWriter(new StringWriter()));
        var current = pages.getPageContext(servlet, request, response, null, false, 512, true);
        try {
            assertEquals(Set.of(current), pages.active);
            assertSame(request, current.getRequest());
            assertEquals(factory.getEngineInfo().getSpecificationVersion(),
                    pages.getEngineInfo().getSpecificationVersion());
        } finally {
            pages.releasePageContext(current);
        }
        assertTrue(pages.active.isEmpty());
        assertThrows(IllegalStateException.class, () -> pages.releasePageContext(current));
    }

    static class PageLocale extends Config implements AutoCloseable {
        final PageContext page;
        final Object previous;
        PageLocale(PageContext page, Locale locale) {
            super();
            this.page = page;
            previous = get(page, FMT_LOCALE, PageContext.PAGE_SCOPE);
            set(page, FMT_LOCALE, locale, PageContext.PAGE_SCOPE);
        }
        public void close() {
            if (previous == null) remove(page, FMT_LOCALE, PageContext.PAGE_SCOPE);
            else set(page, FMT_LOCALE, previous, PageContext.PAGE_SCOPE);
        }
    }

    static class Labels extends jakarta.servlet.jsp.jstl.fmt.LocaleSupport {
        final PageContext page;
        Labels(PageContext page) { super(); this.page = page; }
        String lookup(String key) { return getLocalizedMessage(page, key); }
    }

    @Test void scopedLocalesRestorePreviousSettingsAfterNestedRendering() {
        var context = page();
        var labels = new Labels(context);
        var bundle = new ListResourceBundle() {
            public Object[][] getContents() { return new Object[][]{{"title", "Inventory"}}; }
        };
        Config.set(context, Config.FMT_LOCALIZATION_CONTEXT,
                new jakarta.servlet.jsp.jstl.fmt.LocalizationContext(bundle), PageContext.PAGE_SCOPE);
        try (var outer = new PageLocale(context, Locale.US)) {
            try (var inner = new PageLocale(context, Locale.JAPAN)) {
                assertEquals(Locale.JAPAN, Config.find(context, Config.FMT_LOCALE));
                assertEquals("Inventory", labels.lookup("title"));
            }
            assertEquals(Locale.US, Config.find(context, Config.FMT_LOCALE));
            assertEquals("???unavailable???", labels.lookup("unavailable"));
        }
        assertNull(Config.get(context, Config.FMT_LOCALE, PageContext.PAGE_SCOPE));
    }

    static class Preview extends jakarta.servlet.jsp.jstl.sql.ResultSupport {
        final int limit;
        Preview(int limit) { super(); this.limit = limit; }
        jakarta.servlet.jsp.jstl.sql.Result read(java.sql.ResultSet cursor) { return toResult(cursor, limit); }
    }

    @Test void rowLimitRetainsDetachedValuesAndIndicatesMoreRows() throws Exception {
        var preview = new Preview(2);
        jakarta.servlet.jsp.jstl.sql.Result snapshot;
        try (var connection = java.sql.DriverManager.getConnection("jdbc:h2:mem:");
             var statement = connection.createStatement();
             var cursor = statement.executeQuery("SELECT X FROM SYSTEM_RANGE(1, 3) ORDER BY X")) {
            snapshot = preview.read(cursor);
        }
        assertTrue(snapshot.isLimitedByMaxRows());
        assertEquals(2, snapshot.getRowCount());
        assertEquals(2L, snapshot.getRows()[1].get("X"));
    }
}
