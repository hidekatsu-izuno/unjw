import jakarta.ws.rs.*;
import jakarta.ws.rs.ext.*;
import java.lang.annotation.Annotation;
import java.lang.reflect.Type;

@Path("messages")
public class RestParameterResource {
    public static final class Label {
        private final String value;
        private Label(String value) { this.value = value; }
        public String value() { return value; }
    }
    public record Late(String value) {}
    static int defaults, lazyDefaults;
    public static class Labels implements ParamConverter<Label> {
        public Label fromString(String value) {
            if (value.equals("conflict")) throw new WebApplicationException(
                jakarta.ws.rs.core.Response.status(409).entity("conflict").build());
            if (value.equals("bad")) throw new IllegalArgumentException();
            if (value.equals("default")) defaults++;
            return new Label("converted-" + value);
        }
        public String toString(Label label) { return label.value(); }
    }
    @ParamConverter.Lazy
    public static class Later implements ParamConverter<Late> {
        public Late fromString(String value) {
            if (value.equals("lazy")) lazyDefaults++;
            return new Late(value);
        }
        public String toString(Late v) { return v.value(); }
    }
    public static class Numbers implements ParamConverter<Integer> {
        public Integer fromString(String value) { return Integer.valueOf(value) + 1; }
        public String toString(Integer value) { return value.toString(); }
    }
    @Provider
    public static class Converters implements ParamConverterProvider {
        @SuppressWarnings("unchecked")
        public <T> ParamConverter<T> getConverter(Class<T> raw, Type type, Annotation[] annotations) {
            if (type != raw || annotations.length == 0) throw new AssertionError();
            if (raw == Label.class) return (ParamConverter<T>)new Labels();
            if (raw == Late.class) return (ParamConverter<T>)new Later();
            if (raw == Integer.class || raw == int.class && annotations.length > 1) return (ParamConverter<T>)new Numbers();
            return null;
        }
    }
    @GET @Path("defaults")
    public String defaults() { return defaults + ":" + lazyDefaults; }
    @GET @Path("convert/{key}")
    public String convert(@PathParam("key") Label key,
                          @QueryParam("q") @DefaultValue("default") Label q,
                          @QueryParam("l") @DefaultValue("lazy") Late l,
                          @HeaderParam("X-Input") Label header,
                          @QueryParam("n") Integer n) {
        return key.value()+":"+q.value()+":"+l.value()+":"+header.value()+":"+n;
    }
    @GET @Path("params")
    public String params(@MatrixParam("m") java.util.List<String> tags,
                         @MatrixParam("m") @Encoded String matrix,
                         @CookieParam("tag") Label cookie,
                         @QueryParam("x") @Encoded String raw,
                         @QueryParam("x") String decoded) {
        return tags + ":" + matrix + ":" + cookie.value() + ":" + raw + ":" + decoded;
    }
    @GET @Path("many")
    public String many(@QueryParam("n") @DefaultValue("3") java.util.List<Integer> values) {
        return values.toString();
    }
    @POST @Path("fields") @Consumes("application/x-www-form-urlencoded")
    public String fields(@FormParam("tag") @DefaultValue("none") Label tag,
                         @FormParam("n") @DefaultValue("4") java.util.List<Integer> values,
                         @FormParam("s") String s, @FormParam("count") int count) {
        return tag.value() + ":" + values + ":" + s + ":" + count;
    }
    @POST @Path("wire") @Consumes("application/x-www-form-urlencoded")
    public String wire(@FormParam("s") @Encoded String raw, @FormParam("s") String decoded,
                       @Encoded @FormParam("s") java.util.List<String> all) {
        return raw + ":" + decoded + ":" + all;
    }
    @GET @Path("primitive")
    public String primitive(@QueryParam("n") @Encoded int n) { return "n=" + n; }
    @GET @Path("spelling/{key}")
    public String spelling(@Encoded @PathParam("key") String raw, @PathParam("key") String value) {
        return raw + ":" + value;
    }

    @GET @Encoded @Path("span/{prefix:.+}-{key:.+}-end")
    public String span(@PathParam("key") String key, @QueryParam("x") String query,
                       @MatrixParam("m") String matrix) {
        return key + ":" + query + ":" + matrix;
    }

    @Encoded @Path("messages/encoded")
    public static class EncodedResource {
        @POST @Path("{key}") @Consumes("application/x-www-form-urlencoded")
        public String encoded(@PathParam("key") String key, @QueryParam("x") String query,
                              @FormParam("s") String field) {
            return key + ":" + query + ":" + field;
        }
    }

    @GET @Path("plain/{key}")
    public String plain(@PathParam("key") String key, @QueryParam("n") int n) {
        return key + ":" + n;
    }
}
