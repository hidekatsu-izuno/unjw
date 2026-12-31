// SPDX-License-Identifier: Apache-2.0

package others;

import jakarta.annotation.Resource;
import jakarta.annotation.security.RunAs;
import jakarta.annotation.sql.DataSourceDefinition;
import jakarta.annotation.sql.DataSourceDefinitions;
import jakarta.servlet.DispatcherType;
import jakarta.servlet.annotation.*;
import jakarta.servlet.annotation.ServletSecurity.EmptyRoleSemantic;
import jakarta.servlet.annotation.ServletSecurity.TransportGuarantee;
import jakarta.transaction.Transactional;
import jakarta.websocket.server.ServerEndpoint;
import jakarta.ws.rs.*;
import org.junit.jupiter.api.Test;

import static org.junit.jupiter.api.Assertions.*;

class EndpointAnnotationTest {
    @WebServlet(name = "upload", displayName = "Upload", description = "Files", urlPatterns = "/files/*",
            asyncSupported = true, loadOnStartup = 3, smallIcon = "a", largeIcon = "b",
            initParams = @WebInitParam(name = "size", value = "10", description = "Limit"))
    @MultipartConfig(location = "uploads", maxFileSize = 1024, maxRequestSize = 4096, fileSizeThreshold = 16)
    @ServletSecurity(value = @HttpConstraint(EmptyRoleSemantic.DENY),
            httpMethodConstraints = @HttpMethodConstraint(value = "PUT", rolesAllowed = {"staff", "admin"},
                    transportGuarantee = TransportGuarantee.CONFIDENTIAL))
    @RunAs("staff")
    static class Upload {}

    @WebFilter(filterName = "audit", servletNames = "upload", displayName = "Audit", description = "Events",
            initParams = @WebInitParam(name = "level", value = "info"), asyncSupported = true,
            dispatcherTypes = {DispatcherType.ASYNC, DispatcherType.REQUEST}, smallIcon = "s", largeIcon = "l")
    @HandlesTypes({Upload.class, Runnable.class})
    @WebListener("events")
    static class Audit {}

    @Test
    void servletMetadataRetainsNestedParameters() {
        WebServlet servlet = Upload.class.getAnnotation(WebServlet.class);
        assertEquals("upload", servlet.name());
        assertEquals("Upload", servlet.displayName());
        assertEquals("Files", servlet.description());
        assertArrayEquals(new String[]{"/files/*"}, servlet.urlPatterns());
        assertEquals(0, servlet.value().length);
        assertTrue(servlet.asyncSupported());
        assertEquals(3, servlet.loadOnStartup());
        assertEquals("a", servlet.smallIcon());
        assertEquals("b", servlet.largeIcon());
        WebInitParam param = servlet.initParams()[0];
        assertEquals("size", param.name());
        assertEquals("10", param.value());
        assertEquals("Limit", param.description());
        assertEquals("staff", Upload.class.getAnnotation(RunAs.class).value());
    }

    @Test
    void filterDispatcherTypesAreDefensivelyCopied() {
        WebFilter filter = Audit.class.getAnnotation(WebFilter.class);
        assertEquals("audit", filter.filterName());
        assertEquals("Audit", filter.displayName());
        assertEquals("Events", filter.description());
        assertTrue(filter.asyncSupported());
        assertEquals("s", filter.smallIcon());
        assertEquals("l", filter.largeIcon());
        assertEquals("info", filter.initParams()[0].value());
        assertArrayEquals(new String[]{"upload"}, filter.servletNames());
        assertEquals(0, filter.urlPatterns().length);
        assertEquals(0, filter.value().length);
        filter.dispatcherTypes()[0] = DispatcherType.ERROR;
        assertArrayEquals(new DispatcherType[]{DispatcherType.ASYNC, DispatcherType.REQUEST}, filter.dispatcherTypes());
        assertEquals("events", Audit.class.getAnnotation(WebListener.class).value());
        assertArrayEquals(new Class<?>[]{Upload.class, Runnable.class}, Audit.class.getAnnotation(HandlesTypes.class).value());
    }

    @Test
    void multipartLimitsRetainDistinctUnits() {
        MultipartConfig config = Upload.class.getAnnotation(MultipartConfig.class);
        assertEquals("uploads", config.location());
        assertEquals(1024L, config.maxFileSize());
        assertEquals(4096L, config.maxRequestSize());
        assertEquals(16, config.fileSizeThreshold());
    }

    @Test
    void methodRulesAndDefaultRulesRemainSeparate() {
        ServletSecurity policy = Upload.class.getAnnotation(ServletSecurity.class);
        HttpConstraint fallback = policy.value();
        assertEquals(EmptyRoleSemantic.DENY, fallback.value());
        assertEquals(TransportGuarantee.NONE, fallback.transportGuarantee());
        assertEquals(0, fallback.rolesAllowed().length);
        HttpMethodConstraint put = policy.httpMethodConstraints()[0];
        assertEquals("PUT", put.value());
        assertEquals(TransportGuarantee.CONFIDENTIAL, put.transportGuarantee());
        assertEquals(EmptyRoleSemantic.PERMIT, put.emptyRoleSemantic());
        assertArrayEquals(new String[]{"staff", "admin"}, put.rolesAllowed());
    }

    @DataSourceDefinition(name = "jdbc/a", className = "example.Source", databaseName = "sample",
            description = "local", initialPoolSize = 2, minPoolSize = 1, maxIdleTime = 60,
            isolationLevel = 4, loginTimeout = 9, maxStatements = 20, portNumber = 1234, url = "jdbc:sample")
    @DataSourceDefinition(name = "jdbc/b", className = "example.Other")
    @Resource(lookup = "jdbc/a", mappedName = "db", description = "primary")
    @Transactional(dontRollbackOn = IllegalArgumentException.class)
    static class Store {}

    @Test
    void repeatedDataSourcesKeepDefaultsIsolated() {
        var sources = Store.class.getAnnotation(DataSourceDefinitions.class).value();
        assertEquals(2, sources.length);
        var db = sources[0];
        assertEquals("example.Source", db.className());
        assertEquals("sample", db.databaseName());
        assertEquals("local", db.description());
        assertEquals(2, db.initialPoolSize());
        assertEquals(1, db.minPoolSize());
        assertEquals(60, db.maxIdleTime());
        assertEquals(4, db.isolationLevel());
        assertEquals(9, db.loginTimeout());
        assertEquals(20, db.maxStatements());
        assertEquals(1234, db.portNumber());
        assertEquals("jdbc:sample", db.url());
        assertEquals("", db.user());
        assertEquals("", db.password());
        assertEquals("example.Other", sources[1].className());
        var resource = Store.class.getAnnotation(Resource.class);
        assertEquals("jdbc/a", resource.lookup());
        assertEquals("db", resource.mappedName());
        assertEquals("primary", resource.description());
        assertArrayEquals(new Class<?>[]{IllegalArgumentException.class},
                Store.class.getAnnotation(Transactional.class).dontRollbackOn());
    }

    @ApplicationPath("/v1")
    @ServerEndpoint("/chat/{room}")
    static class Endpoint {
        void read(@CookieParam("session") @HeaderParam("token") @FormParam("input") @MatrixParam("key")
                  @QueryParam("q") @DefaultValue("all") @jakarta.websocket.server.PathParam("room") String input) {}
    }

    @Test
    void requestBindingNamesRemainDistinct() throws Exception {
        var p = Endpoint.class.getDeclaredMethod("read", String.class).getParameters()[0];
        assertEquals("/v1", Endpoint.class.getAnnotation(ApplicationPath.class).value());
        assertEquals(0, Endpoint.class.getAnnotation(ServerEndpoint.class).decoders().length);
        assertEquals("session", p.getAnnotation(CookieParam.class).value());
        assertEquals("token", p.getAnnotation(HeaderParam.class).value());
        assertEquals("input", p.getAnnotation(FormParam.class).value());
        assertEquals("key", p.getAnnotation(MatrixParam.class).value());
        assertEquals("q", p.getAnnotation(QueryParam.class).value());
        assertEquals("all", p.getAnnotation(DefaultValue.class).value());
        assertEquals("room", p.getAnnotation(jakarta.websocket.server.PathParam.class).value());
    }
}
