import jakarta.ws.rs.*;
import jakarta.ws.rs.core.*;
import jakarta.ws.rs.container.ContainerRequestContext;
import jakarta.ws.rs.container.ContainerRequestFilter;
import jakarta.ws.rs.container.ContainerResponseFilter;
import jakarta.ws.rs.container.ContainerResponseContext;
import jakarta.ws.rs.ext.*;
import java.io.*;
import java.lang.annotation.Annotation;
import java.lang.reflect.Type;
import java.nio.charset.StandardCharsets;
import java.util.Set;

public class RestServerProvidersProbe extends Application {
    static SeBootstrap.Instance live;
    public record Message(String value) {}

    @Produces("application/example") @Consumes("application/example")
    public static class Writer implements MessageBodyWriter<Message>, MessageBodyReader<Message> {
        final String prefix;
        int calls;
        public Writer(String prefix) { this.prefix=prefix; }
        public boolean isReadable(Class<?> raw, Type type, Annotation[] annotations, MediaType media) {
            return raw==Message.class && type==raw && media.getSubtype().equals("example");
        }
        public Message readFrom(Class<Message> raw, Type type, Annotation[] annotations, MediaType media,
                                MultivaluedMap<String,String> headers, InputStream stream) throws IOException {
            return new Message(headers.getFirst("X-INPUT")+":"+calls+":"+new String(stream.readAllBytes(),StandardCharsets.UTF_8));
        }
        public boolean isWriteable(Class<?> raw, Type type, Annotation[] annotations, MediaType media) {
            return raw==Message.class && type==raw && annotations.length>0;
        }
        public void writeTo(Message value, Class<?> raw, Type type, Annotation[] annotations,
                            MediaType media, MultivaluedMap<String,Object> headers,
                            OutputStream output) throws IOException {
            if (value.value()==null) throw new IOException("writer failed");
            headers.putSingle("X-Writer",prefix+ ++calls);
            output.write((prefix+value.value()).getBytes(StandardCharsets.UTF_8));
        }
    }
    @Provider @Produces("application/example")
    public static class Hidden extends Writer {
        public Hidden() { super("hidden"); throw new AssertionError("unregistered"); }
    }
    @Produces("text/plain") @Consumes("text/plain")
    public static class Other extends Writer {
        public Other() { super("other"); }
    }
    @NameBinding
    @java.lang.annotation.Retention(java.lang.annotation.RetentionPolicy.RUNTIME)
    public @interface Signed {}

    @NameBinding
    @java.lang.annotation.Retention(java.lang.annotation.RetentionPolicy.RUNTIME)
    public @interface Extra {}

    @Signed @Extra @jakarta.annotation.Priority(30)
    public static class Both implements WriterInterceptor {
        public void aroundWriteTo(WriterInterceptorContext c) throws IOException {
            c.setEntity("both:" + c.getEntity());
            c.proceed();
        }
    }

    public static class Base {
        @Context public UriInfo current;
        @Context public jakarta.ws.rs.container.ResourceInfo target;
        @Context public Application application;
        private HttpHeaders headers;
        private int injections;
        @Context public void setHeaders(HttpHeaders value) {
            headers=value;
            injections++;
            try {
                headers.getCookies();
                throw new AssertionError("headers accessible during registration");
            } catch (IllegalStateException expected) {}
        }
        private void check(String method,String tag) {
            if (injections!=1 || !(application instanceof RestServerProvidersProbe)
                    || !target.getResourceMethod().getName().equals(method)
                    || target.getResourceClass()!=BoundResource.class
                    || current.getMatchedResources().get(0)!=this
                    || !tag.equals(headers.getCookies().get("tag").getValue()))
                throw new AssertionError("stale singleton context");
        }
        @Extra @GET @Path("both") @Produces("text/plain")
        public String inherited() { check("inherited","guest"); return "inherited"; }
        @GET @Path("one") @Produces("text/plain")
        public String one() { check("one","second"); return "one"; }
    }

    @Signed @Path("messages/bound")
    public static class BoundResource extends Base {}

    @NameBinding
    @java.lang.annotation.Retention(java.lang.annotation.RetentionPolicy.RUNTIME)
    public @interface Guarded {}

    @jakarta.ws.rs.container.PreMatching
    public static class Rewrite implements ContainerRequestFilter {
        @Context public UriInfo injectedUri;
        @Context public jakarta.ws.rs.container.ResourceInfo beforeMatch;
        @Context public Request injectedRequest;
        private UriInfo previous;
        private ContainerRequestContext prior;
        public void filter(ContainerRequestContext c) {
            if (previous!=null) {
                try { previous.getPath(); throw new AssertionError("old URI"); }
                catch (IllegalStateException expected) {}
                try { previous.getMatchedResources(); throw new AssertionError("old resources"); }
                catch (IllegalStateException expected) {}
                try { prior.getEntityStream(); throw new AssertionError("old stream"); }
                catch (IllegalStateException expected) {}
            }
            UriInfo info=c.getUriInfo();
            if (beforeMatch.getResourceClass()!=null || beforeMatch.getResourceMethod()!=null
                    || !info.getPath().equals(injectedUri.getPath()))
                throw new AssertionError("pre-match proxy");
            previous=info;
            prior=c;
            if (c.getProperty("before")!=null) throw new AssertionError("duplicate filter");
            c.setProperty("before",info);
            if (!info.getMatchedResources().isEmpty() || !info.getMatchedURIs().isEmpty() || !info.getMatchedResourceTemplate().isEmpty()) throw new AssertionError("premature resource");
            String path=info.getPath();
            if (path.startsWith("messages/capture/") && !info.getPathParameters().isEmpty())
                throw new AssertionError("premature path parameters");
            if (path.startsWith("messages/capture/")) {
                var target=java.net.URI.create("messages/capture/d/f%20x?key=%26#frag");
                var relative=injectedUri.relativize(target);
                if (!"d/f%20x?key=%26#frag".equals(relative.toString())
                        || !info.getRequestUri().resolve(relative).equals(info.resolve(target)))
                    throw new AssertionError("relative sibling " + relative);
                var directory=java.net.URI.create("messages/capture/?key=%23#dir");
                if (!info.getRequestUri().resolve(info.relativize(directory)).equals(info.resolve(directory)))
                    throw new AssertionError("directory link");
                var external=java.net.URI.create("https://other.invalid/api/messages/capture/d");
                if (!external.equals(info.relativize(external))) throw new AssertionError("external URI");
                var parts=info.getPathSegments();
                var last=parts.get(2);
                var raw=info.getPathSegments(false).get(2);
                if (parts.size()!=3 || !"a+bあ".equals(last.getPath())
                        || !"a%2bb%e3%81%82".equals(raw.getPath())
                        || !java.util.List.of("one;two","a+b").equals(last.getMatrixParameters().get("v"))
                        || !"one%3Btwo".equals(raw.getMatrixParameters().getFirst("v")))
                    throw new AssertionError("matrix");
                try { parts.clear(); throw new AssertionError("writable segments"); }
                catch (UnsupportedOperationException expected) {}
            }
            if (path.startsWith("messages/context/")) {
                c.getHeaders().putSingle("x-input","injected");
            }
            if ("messages/conditional".equals(path)) {
                var request=c.getRequest();
                var tag=new EntityTag("v1");
                c.getHeaders().putSingle("If-None-Match","W/\"v1\"");
                if (request.evaluatePreconditions()!=null) throw new AssertionError("absent");
                var response=request.evaluatePreconditions(new java.util.Date(1999L),tag).build();
                if (!tag.equals(response.getEntityTag())) throw new AssertionError("missing validator");
                c.abortWith(response);
            } else if ("messages/variant-choice".equals(path)) {
                var request=c.getRequest();
                if (!"GET".equals(request.getMethod())) throw new AssertionError("request method");
                c.getHeaders().putSingle("Accept","application/json,text/plain;q=0.6");
                c.getHeaders().putSingle("Accept-Language","ja,en;q=0.1");
                c.getHeaders().putSingle("Accept-Encoding","gzip,identity;q=0");
                var rejected=new Variant(MediaType.APPLICATION_JSON_TYPE,"ja",null);
                var other=new Variant(MediaType.APPLICATION_JSON_TYPE,"en","gzip");
                var winner=new Variant(MediaType.TEXT_PLAIN_TYPE,"ja-JP","gzip");
                if (request.selectVariant(java.util.List.of(rejected,other,winner))!=winner)
                    throw new AssertionError("variant choice");
                try { request.selectVariant(java.util.List.of()); throw new AssertionError("empty variants"); }
                catch (IllegalArgumentException expected) {}
                c.abortWith(Response.ok("selected","text/plain").build());
            } else if ("messages/dates".equals(path)) {
                var request=c.getRequest();
                c.getHeaders().putSingle("If-Modified-Since","Thu, 01 Jan 1970 00:00:01 GMT");
                if (request.evaluatePreconditions(new java.util.Date(1999L)).build().getStatus()!=304)
                    throw new AssertionError("precision");
                c.getHeaders().putSingle("If-Match","*");
                c.abortWith(request.evaluatePreconditions().build());
            } else if ("messages/early".equals(path)) {
                var cookies=c.getCookies();
                if (!"guest".equals(cookies.get("tag").getValue())
                        || !"2".equals(cookies.get("other").getValue()))
                    throw new AssertionError("request cookies");
                try { cookies.clear(); throw new AssertionError("writable cookies"); }
                catch (UnsupportedOperationException expected) {}
                c.getHeaders().putSingle("Accept","text/*;q=0.2, text/plain, application/json;q=0.8");
                c.getHeaders().putSingle("Accept-Language","en;q=0.1, ja-JP, fr;q=0.7");
                var languages=c.getAcceptableLanguages();
                var types=c.getAcceptableMediaTypes();
                if (!"ja".equals(languages.get(0).getLanguage()) || !"fr".equals(languages.get(1).getLanguage())
                        || !"plain".equals(types.get(0).getSubtype()) || !"json".equals(types.get(1).getSubtype()))
                    throw new AssertionError("preferences");
                try { types.clear(); throw new AssertionError("writable media list"); }
                catch (UnsupportedOperationException expected) {}
                try { languages.clear(); throw new AssertionError("writable language list"); }
                catch (UnsupportedOperationException expected) {}
                c.abortWith(Response.status(403).type("text/plain").entity("early").build());
            } else if ("messages/rewrite".equals(path)) {
                c.setMethod("GET");
                c.setRequestUri(java.net.URI.create("messages/rewritten?x=one%20two&k=a%26b&k=two"));
                if (!"GET".equals(injectedRequest.getMethod())
                        || !"messages/rewritten".equals(injectedUri.getPath(false))
                        || !"messages/rewritten".equals(info.getPath(false))
                        || !"x=one%20two&k=a%26b&k=two".equals(info.getRequestUri().getRawQuery()))
                    throw new AssertionError("stale URI");
                var q=info.getQueryParameters();
                if (!q.get("k").equals(java.util.List.of("a&b","two"))
                        || !"one two".equals(q.getFirst("x"))
                        || !"one%20two".equals(info.getQueryParameters(false).getFirst("x")))
                    throw new AssertionError("query");
                try { q.add("k","three"); throw new AssertionError("writable list"); }
                catch (UnsupportedOperationException expected) {}
                try { q.clear(); throw new AssertionError("writable query"); }
                catch (UnsupportedOperationException expected) {}
            } else if ("messages/base".equals(path)) {
                c.setRequestUri(info.getBaseUri().resolve("/other/"),
                    java.net.URI.create("messages/rewritten?x=three"));
                if (!"/other/".equals(info.getBaseUri().getPath()))
                    throw new AssertionError("stale base");
            }
        }
    }

    @NameBinding
    @java.lang.annotation.Retention(java.lang.annotation.RetentionPolicy.RUNTIME)
    public @interface Captured {}

    @Captured
    public static class PathFilter implements ContainerRequestFilter {
        public void filter(ContainerRequestContext c) {
            UriInfo info=c.getUriInfo();
            if (!"a+bあ".equals(info.getPathParameters().getFirst("key"))
                    || !"a%2bb%e3%81%82".equals(info.getPathParameters(false).getFirst("key")))
                throw new AssertionError("path parameter");
            if (info.getPath().startsWith("messages/capture/")) {
                if (!info.getMatchedURIs(false).equals(java.util.List.of(
                        "messages/capture/a%2bb%e3%81%82;v=one%3Btwo;v=a+b","messages"))
                        || !info.getMatchedResourceTemplate().equals("/api/messages/capture/{key};v=one%3Btwo;v=a+b"))
                    throw new AssertionError("matched paths");
            }
        }
    }

    @Guarded @jakarta.annotation.Priority(10)
    public static class Guard implements ContainerRequestFilter, ContainerResponseFilter {
        private final SecurityContext security;
        public Guard(@Context Application app, @Context SecurityContext security) {
            if (!(app instanceof RestServerProvidersProbe)) throw new AssertionError("provider application");
            this.security=security;
        }
        @Context public HttpHeaders headers;
        private jakarta.ws.rs.container.ResourceInfo resource;
        private int injections;
        @Context public void setResource(jakarta.ws.rs.container.ResourceInfo value) {
            injections++;
            resource=value;
        }
        public void filter(ContainerRequestContext c, ContainerResponseContext r) {
            var matched=c.getUriInfo().getMatchedResources();
            if ("GET".equals(c.getMethod()) ? !matched.isEmpty()
                    : matched.size()!=1 || !(matched.get(0) instanceof Resource))
                throw new AssertionError("wrong resource");
            if (c.getProperty("instance")!=this) throw new AssertionError("different request context");
            if (injections!=1 || resource.getResourceClass()!=Resource.class
                    || resource.getResourceMethod()==null
                    || !"test".equals(security.getAuthenticationScheme())
                    || !"test".equals(c.getSecurityContext().getAuthenticationScheme()))
                throw new AssertionError("lost context");
            try {
                c.setSecurityContext(c.getSecurityContext());
                throw new AssertionError("mutable security context in response");
            } catch (IllegalStateException expected) {}
            try {
                c.setEntityStream(new ByteArrayInputStream(new byte[0]));
                throw new AssertionError("mutable input in response");
            } catch (IllegalStateException expected) {}
            r.getHeaders().putSingle("X-Guard",c.getMethod()+"/"+r.getStatus());
        }
        public void filter(ContainerRequestContext c) throws IOException {
            if (c.getProperty("before")!=c.getUriInfo()) throw new AssertionError("lost context");
            try { c.setMethod("GET"); throw new AssertionError("late method"); }
            catch (IllegalStateException expected) {}
            try { c.setRequestUri(c.getUriInfo().getRequestUri()); throw new AssertionError("late URI"); }
            catch (IllegalStateException expected) {}
            if (c.getProperty("guard")!=null) throw new AssertionError("leaked property");
            if (!"received".equals(c.getHeaderString("x-input"))) throw new AssertionError("header");
            if (!c.containsHeaderString("X-Input","received"::equals)
                    || c.containsHeaderString("Missing",v->true)) throw new AssertionError("request lookup");
            if (security.getAuthenticationScheme()!=null || !"received".equals(headers.getHeaderString("X-Input")))
                throw new AssertionError("stale filter proxy");
            var identity = c.getSecurityContext();
            if (identity.isSecure() || identity.getUserPrincipal()!=null
                    || identity.getAuthenticationScheme()!=null || identity.isUserInRole("admin"))
                throw new AssertionError("unexpected identity");
            c.setSecurityContext(new SecurityContext() {
                public boolean isSecure() { return false; }
                public String getAuthenticationScheme() { return "test"; }
                public boolean isUserInRole(String role) { return false; }
                public java.security.Principal getUserPrincipal() { return null; }
            });
            c.setProperty("instance",this);
            if ("GET".equals(c.getMethod())) {
                c.abortWith(Response.status(403).entity("blocked").type("text/plain").build());
                return;
            }
            if (!c.hasEntity() || c.getEntityStream().read()!='x') throw new AssertionError("entity");
            c.setProperty("guard","passed");
            c.getHeaders().putSingle("X-Input","filtered");
            if (!"filtered".equals(headers.getHeaderString("X-Input")))
                throw new AssertionError("stale injected headers");
        }
    }
    @Guarded @jakarta.annotation.Priority(20)
    public static class Second implements ContainerRequestFilter {
        public void filter(ContainerRequestContext c) throws IOException {
            if (!"passed".equals(c.getProperty("guard"))) throw new AssertionError("order/abort");
            String rest = new String(c.getEntityStream().readAllBytes(),StandardCharsets.UTF_8);
            if ("large".equals(rest)) {
                c.setEntityStream(new InputStream() {
                    private int reads;
                    public int read() {
                        if (++reads > 1025) throw new AssertionError("read beyond limit");
                        return 65;
                    }
                });
            } else {
                c.setEntityStream(new ByteArrayInputStream(("new:"+rest).getBytes(StandardCharsets.UTF_8)));
            }
        }
    }

    @NameBinding
    @java.lang.annotation.Retention(java.lang.annotation.RetentionPolicy.RUNTIME)
    public @interface Decorate {}

    @Decorate @jakarta.annotation.Priority(20)
    public static class Outer implements ContainerResponseFilter {
        public void filter(ContainerRequestContext req, ContainerResponseContext response) {
            if (!"GET".equals(req.getMethod())) throw new AssertionError("method");
            req.setProperty("outer",response.getStatus());
            if (response.hasEntity() && response.getEntityClass()!=String.class)
                throw new AssertionError("entity class");
            var headers = response.getHeaders();
            response.setStatus(202);
            headers.putSingle("X-Live","retained");
        }
    }

    @Decorate @jakarta.annotation.Priority(10)
    public static class Inner implements ContainerResponseFilter {
        public void filter(ContainerRequestContext req, ContainerResponseContext response) throws IOException {
            if (response.getStatus()!=202) throw new AssertionError("wrong order");
            String value = req.getProperty("outer")+":"+response.getEntity();
            var headers = response.getHeaders();
            response.setEntity(value,new Annotation[0],MediaType.TEXT_PLAIN_TYPE);
            if (!"retained".equals(response.getHeaderString("X-Live"))) throw new AssertionError("stale header map");
            if (response.getEntityAnnotations().length!=0) throw new AssertionError("annotations");
            headers.add("X-Items","first, second");
            headers.add("X-Items","third; fourth");
            if (!response.containsHeaderString("x-items","second"::equals)
                    || !response.containsHeaderString("X-ITEMS","[;:]","fourth"::equals)
                    || !response.containsHeaderString("X-Items",null,"third; fourth"::equals)
                    || response.containsHeaderString("X-Items",null,"third"::equals))
                throw new AssertionError("response lookup");
            headers.putSingle("X-Ordered","yes");
            OutputStream sink=response.getEntityStream();
            response.setEntityStream(new OutputStream() {
                public void write(int b) throws IOException { sink.write(b); }
                public void close() throws IOException { sink.write('!'); }
            });
        }
    }

    @ConstrainedTo(RuntimeType.CLIENT)
    @jakarta.ws.rs.container.PreMatching
    public static class ClientOnly extends Writer implements WriterInterceptor, ContainerRequestFilter {
        public void filter(ContainerRequestContext c) { throw new AssertionError("client filter ran on server"); }
        public ClientOnly() { super("client"); throw new AssertionError("client class constructed on server"); }
        public void aroundWriteTo(WriterInterceptorContext c) { throw new AssertionError(); }
    }
    @Signed @jakarta.annotation.Priority(20)
    public static class Envelope implements ReaderInterceptor, WriterInterceptor {
        public Object aroundReadFrom(ReaderInterceptorContext c) throws IOException {
            if (c.getProperty("owner")!=null) throw new AssertionError("stale");
            c.setProperty("owner",this);
            String result = "read:" + c.proceed();
            return c.getProperty("guard")==null ? result : c.getProperty("guard")+":"+result;
        }
        public void aroundWriteTo(WriterInterceptorContext c) throws IOException {
            c.getHeaders().putSingle("X-Chain", c.getProperty("owner")==this ? "same" : "fresh");
            c.setEntity("write:" + c.getEntity());
            c.proceed();
        }
    }
    @Signed @jakarta.annotation.Priority(10)
    public static class Prefix implements WriterInterceptor {
        public void aroundWriteTo(WriterInterceptorContext c) throws IOException {
            c.getOutputStream().write('[');
            c.setEntity("prefix:" + c.getEntity());
            c.proceed();
            c.getOutputStream().write(']');
        }
    }
    public Set<Class<?>> getClasses() { return Set.of(Resource.class,WithContext.class,Other.class,Guard.class,Inner.class,Both.class,ClientOnly.class,Envelope.class,RestParameterResource.class,RestParameterResource.EncodedResource.class,RestInjectionResource.class); }
    public Set<Object> getSingletons() { return Set.of(new PathFilter(),new Rewrite(),new Outer(),new Second(),new BoundResource(),new Prefix(),new Writer("single"), new RestParameterResource.Converters()); }

    @Path("messages/context")
    public static class WithContext {
        private final UriInfo info;
        @Context public Request request;
        @Context public jakarta.ws.rs.container.ResourceInfo resource;
        private HttpHeaders headers;
        public WithContext(@Context UriInfo info) { this.info=info; }
        @Context public void setHeaders(HttpHeaders headers) { this.headers=headers; }

        @GET @Path("{key}") @Produces("text/plain")
        public String read(@Context Application application, @Context SecurityContext security,
                           @Context UriInfo again, @PathParam("key") String key) {
            if (info!=again || info.getMatchedResources().get(0)!=this)
                throw new AssertionError("context identity");
            if (!(application instanceof RestServerProvidersProbe) || security.isSecure()
                    || resource.getResourceClass()!=WithContext.class
                    || !"read".equals(resource.getResourceMethod().getName()))
                throw new AssertionError("context target");
            var all=headers.getRequestHeaders();
            if (!"injected".equals(all.getFirst("X-Input"))
                    || !headers.containsHeaderString("x-input","injected"::equals)
                    || headers.getRequestHeader("Absent")!=null)
                throw new AssertionError("header view");
            try { all.clear(); throw new AssertionError("mutable headers"); }
            catch (UnsupportedOperationException expected) {}
            try { headers.getRequestHeader("x-input").clear(); throw new AssertionError("mutable values"); }
            catch (UnsupportedOperationException expected) {}
            return request.getMethod()+":"+key+":"+info.getPathParameters().getFirst("key")
                    +":"+headers.getCookies().get("tag").getValue();
        }
    }

    @Path("messages")
    public static class Resource {
        @Captured @GET @Path("capture/{key}") @Produces("text/plain")
        public String raw(@Encoded @PathParam("key") String raw, @PathParam("key") String decoded) {
            return raw + "/" + decoded;
        }
        @Captured @Encoded @GET @Path("group/p-{key:.+}-end") @Produces("text/plain")
        public String group(@PathParam("key") String raw) { return raw; }
        @GET @Path("rewritten") @Produces("text/plain")
        public String rewritten(@QueryParam("x") String x) { return x; }

        @GET @Produces("application/example")
        public Message direct() { return new Message("direct"); }

        @GET @Path("response")
        public Response response() {
            return Response.status(201).header("X-Original","intact")
                .type("application/example").entity(new Message("response")).build();
        }
        @GET @Path("other") @Produces("text/plain")
        public Message other() { return new Message("other"); }
        @POST @Produces("application/example")
        public Message echo(Message value) { return value; }
        @Signed @POST @Path("chain") @Produces("text/plain")
        public String chain(String value) { return value; }
        @Decorate @GET @Path("decorated")
        public String decorated() { return "ok"; }
        @Decorate @Signed @GET @Path("decorated/chain")
        public String chained() { return "ok"; }
        @Decorate @GET @Path("decorated/empty")
        public String empty() { return null; }
        @Decorate @GET @Path("decorated/exception")
        public String failed() { throw new WebApplicationException(Response.status(409).entity("error").build()); }
        @Guarded @GET @Path("filter") @Produces("text/plain")
        public String blocked() { throw new AssertionError("filter did not abort"); }
        @Guarded @Signed @POST @Path("filter") @Produces("text/plain")
        public String filtered(@HeaderParam("X-Input") String header, String entity) {
            return header+":"+entity;
        }
        @Extra @GET @Path("extra") @Produces("text/plain")
        public String extra() { return "unbound"; }
        @Signed @GET @Path("chain") @Produces("text/plain")
        public String fresh() { return "new"; }
        @POST @Path("text")
        public String text(String value) { return value; }
        @POST @Path("bytes")
        public byte[] bytes(byte[] value) { return value; }
        @GET @Path("negotiated") @Produces({"application/example","text/plain"})
        public Message negotiated() { return new Message("selected"); }
        @POST @Path("limited") @Consumes("text/plain")
        public String limited(String text) { return text; }
        @GET @Path("variant") @Produces("text/plain")
        public String plain() { return "plain"; }
        @GET @Path("variant") @Produces("application/json")
        public String json() { return "42"; }
        @POST @Path("variant/{key}") @Consumes("text/plain") @Produces("text/plain")
        public String textVariant(@PathParam("key") String key, String text) {
            return key + ":" + text;
        }
        @POST @Path("variant/{id}") @Consumes("application/octet-stream") @Produces("application/octet-stream")
        public byte[] binaryVariant(byte[] bytes) { return bytes; }
        @GET @Path("latin") @Produces("text/plain;charset=ISO-8859-1")
        public String latin() { return "café"; }
        @GET @Path("error") @Produces("application/example")
        public Message error() { return new Message(null); }
        @GET @Path("stop")
        public String stop() { live.stop().toCompletableFuture().join(); return "stopped"; }
    }
    public static void main(String[] args) {
        var config=SeBootstrap.Configuration.builder().host("127.0.0.1").port(0).rootPath("/api")
            .property("unjw.rest.maxRequestBytes",1024).build();
        live=SeBootstrap.start(new RestServerProvidersProbe(),config).toCompletableFuture().join();
        System.out.println(live.configuration().port());
        System.out.flush();
    }
}
