import jakarta.ws.rs.*;
import jakarta.ws.rs.client.*;
import jakarta.ws.rs.core.*;
import jakarta.ws.rs.ext.*;
import java.io.*;
import java.lang.annotation.Annotation;
import java.lang.reflect.Type;

public class RestWriterProbe {
    static final class Payload {
        final String text;
        Payload(String text) { this.text = text; }
    }
    static String calls = "";

    public static class Broad implements MessageBodyWriter<Object> {
        public boolean isWriteable(Class<?> raw, Type type, Annotation[] a, MediaType m) {
            throw new AssertionError("wrong writer");
        }
        public void writeTo(Object value, Class<?> raw, Type type, Annotation[] a, MediaType m,
                            MultivaluedMap<String,Object> headers, OutputStream stream) {}
    }
    @Produces("application/*")
    public static class Wild implements MessageBodyWriter<Payload> {
        public boolean isWriteable(Class<?> raw, Type type, Annotation[] a, MediaType m) {
            throw new AssertionError("wildcard");
        }
        public void writeTo(Payload value, Class<?> raw, Type type, Annotation[] a, MediaType m,
                            MultivaluedMap<String,Object> headers, OutputStream stream) throws IOException {
            if (value.text.isEmpty()) throw new IOException("empty");
            if (headers.containsKey("X-Writer")) throw new AssertionError("shared headers");
            headers.putSingle("X-Writer", "custom");
            stream.write(value.text.getBytes("UTF-8"));
        }
    }
    @Produces("text/plain")
    public static class Wrong extends Wild {}
    @Produces({"application/*","application/probe"})
    public static class Decline extends Wild {
        public boolean isWriteable(Class<?> raw, Type type, Annotation[] a, MediaType m) {
            calls += "d";
            return false;
        }
    }
    @Produces("application/probe")
    public static class Exact extends Wild {
        public boolean isWriteable(Class<?> raw, Type type, Annotation[] a, MediaType m) {
            if (raw != Payload.class || type != raw || a.length != 0) throw new AssertionError("args");
            calls += "e";
            return true;
        }
    }
    @Consumes("application/reply")
    public static class Reader implements MessageBodyReader<Payload> {
        public boolean isReadable(Class<?> raw, Type type, Annotation[] a, MediaType m) {
            return raw == Payload.class && type == raw && a.length == 0;
        }
        public Payload readFrom(Class<Payload> raw, Type type, Annotation[] a, MediaType m,
                                MultivaluedMap<String,String> headers, InputStream stream) throws IOException {
            if (!"reply".equals(m.getSubtype())) throw new AssertionError("media");
            return new Payload(new String(stream.readAllBytes(), "UTF-8"));
        }
    }
    public abstract static class ArrayReader<T> implements MessageBodyReader<T[]> {}
    @Consumes("application/reply")
    public static class Lists extends ArrayReader<java.util.List<String>> {
        private void verify(Class<?> raw, Type type) {
            if (raw!=java.util.List[].class || !(type instanceof java.lang.reflect.GenericArrayType array)
                    || !(array.getGenericComponentType() instanceof java.lang.reflect.ParameterizedType element)
                    || element.getRawType()!=java.util.List.class
                    || element.getActualTypeArguments()[0]!=String.class)
                throw new AssertionError("lost array component");
        }
        public boolean isReadable(Class<?> raw, Type type, Annotation[] a, MediaType m) {
            verify(raw,type);
            return true;
        }
        @SuppressWarnings("unchecked")
        public java.util.List<String>[] readFrom(Class<java.util.List<String>[]> raw, Type type,
                Annotation[] a, MediaType m, MultivaluedMap<String,String> headers, InputStream stream) throws IOException {
            verify(raw,type);
            String value=new String(stream.readAllBytes(),"UTF-8");
            return (java.util.List<String>[]) new java.util.List<?>[]{java.util.List.of(value)};
        }
    }
    static class Wrap implements ClientRequestFilter {
        public void filter(ClientRequestContext request) throws IOException {
            if (request.hasProperty("token")) throw new AssertionError("shared properties");
            request.setProperty("token", "start");
            OutputStream out = request.getEntityStream();
            if (request.getEntity() instanceof Payload &&
                    (request.getEntityType() != Payload.class || request.getEntityClass() != Payload.class))
                throw new AssertionError("entity metadata");
            if (out != request.getEntityStream()) throw new AssertionError("changed stream");
            out.write('[');
            request.setEntityStream(new BufferedOutputStream(out));
        }
    }
    static class Outer implements WriterInterceptor, ReaderInterceptor {
        public void aroundWriteTo(WriterInterceptorContext ctx) throws IOException {
            if (!"start".equals(ctx.getProperty("token"))) throw new AssertionError("request properties");
            ctx.setProperty("token", "writer");
            ctx.getHeaders().putSingle("X-Chain", "outer");
            ctx.setOutputStream(new BufferedOutputStream(ctx.getOutputStream()));
            ctx.getOutputStream().write('<');
            ctx.proceed();
            ctx.getOutputStream().write('>');
        }
        public Object aroundReadFrom(ReaderInterceptorContext ctx) throws IOException {
            if (!ctx.hasProperty("token") || !"writer".equals(ctx.getProperty("token")))
                throw new AssertionError("response properties");
            ctx.setInputStream(new BufferedInputStream(ctx.getInputStream()));
            Object result = ctx.proceed();
            if (result instanceof InputStream) return result;
            if (result instanceof Payload) return new Payload("read:" + ((Payload)result).text);
            return "read:" + result;
        }
    }
    static class Inner implements WriterInterceptor {
        public void aroundWriteTo(WriterInterceptorContext ctx) throws IOException {
            if (!"outer".equals(ctx.getHeaders().getFirst("X-Chain"))) throw new AssertionError("order");
            if (ctx.getEntity() instanceof String) ctx.setEntity("changed");
            ctx.getOutputStream().write('(');
            ctx.proceed();
            ctx.getOutputStream().write(')');
        }
    }
    public static void main(String[] args) throws IOException {
        try (Client client = ClientBuilder.newClient()) {
            WebTarget target = client.target(args[0]).register(Broad.class, 1)
                .register(Wild.class, 2).register(Wrong.class, 3)
                .register(new Exact(), 20).register(Decline.class, 10);
            target.register(Reader.class).register(Lists.class);
            target.register(new ClientResponseFilter() {
                public void filter(ClientRequestContext req, ClientResponseContext res) {
                    res.setStatus(201);
                    res.setEntityStream(new BufferedInputStream(res.getEntityStream()));
                }
            });
            Invocation request = target.request().buildPost(Entity.entity(new Payload("hello"), "application/probe"));
            if (!"filtered".equals(request.invoke(Payload.class).text)) throw new AssertionError("reply");
            try (Response response = request.invoke()) {
                if (response.getStatus() != 201 || !response.bufferEntity()) throw new AssertionError("buffer");
                if (!"filtered".equals(response.readEntity(new GenericType<Payload>(Payload.class)).text))
                    throw new AssertionError("typed read");
                var lists=response.readEntity(new GenericType<java.util.List<String>[]>() {});
                if (lists.length!=1 || !"filtered".equals(lists[0].get(0))) throw new AssertionError("generic array");
                if (!"filtered".equals(response.readEntity(String.class))) throw new AssertionError("fallback");
            }
            try {
                target.request().post(Entity.entity(new Payload(""), "application/probe"));
                throw new AssertionError("expected failure");
            } catch (ProcessingException expected) {
                if (!(expected.getCause() instanceof IOException)) throw expected;
            }
            if (!"dedede".equals(calls)) throw new AssertionError(calls);
            WebTarget wrapped = client.target(args[0]).register(new Wrap());
            if (!"filtered".equals(wrapped.request().post(Entity.entity("plain", "application/probe"), String.class)))
                throw new AssertionError("wrapped default");
            target.register(new Wrap()).register(new Inner(), 20).register(new Outer(), 10);
            Payload reply = target.request().post(Entity.entity(
                new GenericEntity<Payload>(new Payload("wrapped"), Payload.class), "application/probe"), Payload.class);
            if (!"read:filtered".equals(reply.text)) throw new AssertionError("wrapped custom");
            wrapped.register(new Inner(), 20).register(new Outer(), 10);
            if (!"read:filtered".equals(wrapped.request().post(Entity.entity("plain", "application/probe"), String.class)))
                throw new AssertionError("intercepted default");
            try (Response response = wrapped.request().post(Entity.entity("stream", "application/probe"))) {
                InputStream data = response.readEntity(InputStream.class);
                if (!(data instanceof BufferedInputStream) || data.read() != 'f')
                    throw new AssertionError("wrapped stream prematurely closed");
            }
            WebTarget direct = client.target(args[0]).register(new WriterInterceptor() {
                public void aroundWriteTo(WriterInterceptorContext ctx) throws IOException {
                    if (ctx.hasProperty("written")) throw new AssertionError("property leak");
                    ctx.setProperty("written", "ok");
                    ctx.setMediaType(MediaType.valueOf("application/probe"));
                    ctx.getOutputStream().write('!');
                    ctx.proceed();
                }
            }).register(new ReaderInterceptor() {
                public Object aroundReadFrom(ReaderInterceptorContext ctx) throws IOException {
                    if (!"ok".equals(ctx.getProperty("written"))) throw new AssertionError("chain properties");
                    if (ctx.getType() == String.class) {
                        ctx.setMediaType(MediaType.valueOf("text/plain;charset=ISO-8859-1"));
                        ctx.setInputStream(new ByteArrayInputStream(new byte[] {(byte) 0xe9}));
                    } else {
                        ctx.setInputStream(new ByteArrayInputStream(new byte[] {65, 66}));
                    }
                    return ctx.proceed();
                }
            });
            Invocation binary = direct.request().buildPost(Entity.entity(new byte[] {67}, "application/octet-stream"));
            for (int i=0; i<2; i++) {
                byte[] response = binary.invoke(byte[].class);
                if (response.length != 2 || response[1] != 66) throw new AssertionError("binary chain");
            }
            if (!"é".equals(binary.invoke(String.class)))
                throw new AssertionError("intercepted response charset");
            wrapped.register(new WriterInterceptor() {
                public void aroundWriteTo(WriterInterceptorContext ctx) throws IOException {
                    ctx.getOutputStream().write('!');
                    throw new IOException("stop");
                }
            }, 5);
            try {
                wrapped.request().post(Entity.entity("blocked", "application/probe"));
                throw new AssertionError("interceptor failure sent request");
            } catch (ProcessingException expected) {
                if (!(expected.getCause() instanceof IOException)) throw expected;
            }
        }
        System.out.println("ok");
    }
}
