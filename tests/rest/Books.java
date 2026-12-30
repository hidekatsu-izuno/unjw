package example;

import jakarta.ws.rs.*;
import jakarta.ws.rs.ext.ExceptionMapper;
import jakarta.ws.rs.ext.Provider;
import jakarta.ws.rs.core.GenericEntity;
import jakarta.ws.rs.core.Response;
import jakarta.ws.rs.core.StreamingOutput;
import jakarta.json.*;
import java.util.List;
import java.util.Set;
import java.util.SortedSet;

interface BookRoutes extends BookBase.Defaults {
    @GET @Path("lookup/{id}")
    String lookup(@PathParam("id") int id, @QueryParam("lang") @DefaultValue("en") String lang);

    @GET @Path("hidden/location")
    String hidden(@QueryParam("original") String key);

    @GET @Path("old/location")
    String moved(@QueryParam("old") String key);
}

@Path("/books")
@Produces("text/plain")
public class Books extends BookBase implements BookRoutes, BookBase.Generic<String> {
    public static class BookFailure extends RuntimeException {
        public BookFailure(String message) { super(message); }
    }

    public static class Conflict extends BookFailure {
        public Conflict(String message) { super(message); }
    }

    public static class AlreadyReserved extends Conflict {
        public AlreadyReserved() { super("reserved"); }
    }

    @Provider
    public static class BookMapper implements ExceptionMapper<BookFailure> {
        public Response toResponse(BookFailure failure) {
            if ("empty".equals(failure.getMessage())) return null;
            return Response.status(422).type("text/plain").entity(failure.getMessage()).build();
        }
    }

    @Provider
    @jakarta.annotation.Priority(6000)
    public static class AlternativeConflictMapper implements ExceptionMapper<Conflict> {
        public Response toResponse(Conflict failure) { return Response.serverError().build(); }
    }

    @Provider
    @jakarta.annotation.Priority(1000)
    public static class ConflictMapper implements ExceptionMapper<Conflict> {
        public Response toResponse(Conflict failure) {
            return Response.status(409).header("X-Book", "conflict")
                    .type("text/plain").entity(failure.getMessage()).build();
        }
    }

    public static class StockFailure extends BookFailure {
        public StockFailure(String message) { super(message); }
    }

    public interface ServiceMapper<T extends Throwable> extends ExceptionMapper<T> {}

    public abstract static class BaseMapper<K, E extends Throwable>
            implements ServiceMapper<E> {
        public Response toResponse(E failure) {
            if ("broken".equals(failure.getMessage())) throw new BookFailure("mapper error");
            return Response.status(410).header("X-Book", "stock")
                    .entity(failure.getMessage()).type("text/plain").build();
        }
    }

    public abstract static class StockMapperBase<F extends BookFailure, V>
            extends BaseMapper<V, F> {}

    @Provider
    public static class StockMapper extends StockMapperBase<StockFailure, String> {}

    public interface StateMapping extends ExceptionMapper<IllegalStateException> {}

    @Provider
    public static class StateMapper implements StateMapping {
        public Response toResponse(IllegalStateException failure) {
            return Response.status(412).type("text/plain").entity(failure.getMessage()).build();
        }
    }

    @GET @Path("response/stock")
    public String stock() { throw new StockFailure("out of stock"); }

    @GET @Path("response/state")
    public String state() { throw new IllegalStateException("invalid state"); }

    @GET @Path("mapper-failure")
    public String mapperFailure() { throw new StockFailure("broken"); }

    @GET @Path("response/conflict")
    public String conflict() { throw new AlreadyReserved(); }

    @GET @Path("response/failure")
    public Response failure() { throw new BookFailure("invalid"); }

    @GET @Path("response/ignored")
    public void ignored() { throw new BookFailure("empty"); }

    @GET @Path("response/created")
    public Response created() {
        return Response.created(java.net.URI.create("https://example.org/books/42"))
                .header("X-Book", "first").header("X-Book", "second")
                .entity("東京").type("text/plain;charset=UTF-8").build();
    }

    @GET @Path("response/absent")
    public String absent() {
        throw new NotFoundException(Response.status(404).header("X-Book", "missing")
                .entity("no such book").type("text/plain").build());
    }

    @GET @Path("response/empty")
    public Response emptyResponse() {
        return Response.noContent().header("X-Book", "empty").build();
    }

    @GET @Path("response/bytes") @Produces("application/octet-stream")
    public Response binaryResponse() {
        return Response.ok(new byte[]{0, 1, -1}).build();
    }

    @GET @Path("response/stream") @Produces("application/octet-stream")
    public Response streamingResponse() {
        StreamingOutput body = out -> out.write(new byte[]{65, 0, 66});
        return Response.ok(body).build();
    }

    @GET @Path("response/generic")
    public Response genericResponse() {
        return Response.ok(new GenericEntity<String>("wrapped", String.class)).build();
    }

    @GET @Path("response/json") @Produces("application/json")
    public Response jsonResponse() {
        return Response.ok(Json.createObjectBuilder().add("title", "test").build()).build();
    }

    @Override public String prefix() { return "books"; }

    @Override public String find(String code) {
        return prefix() + ":" + code;
    }

    @Override public String summary() { return "short"; }

    @Override @GET @Path("current/edition")
    public String edition() { return "current"; }

    @Override public String lookup(int id, String lang) {
        return id + ":" + lang;
    }

    @Override public String publish(String editor, String text) {
        return editor + ":" + text;
    }

    @Override public String hidden(@QueryParam("replacement") String key) {
        return key;
    }

    @Override @GET @Path("new/location")
    public String moved(@QueryParam("key") String key) {
        return key;
    }

    public static class Page {
        @QueryParam("page") @DefaultValue("2") public int page;
    }

    public static class Client {
        @CookieParam("user") @DefaultValue("guest") public String user;
        private long version;

        @HeaderParam("X-Version") @DefaultValue("1")
        public void setVersion(long value) { version = value + 1; }
        public long getVersion() { return version; }
    }

    public static class Search extends Page {
        @PathParam("id") public long id;
        @QueryParam("q") public String term;
        @BeanParam public Client client;
    }

    @GET @Path("bean/{id}")
    public String bean(@BeanParam Search search, @QueryParam("tag") String tag) {
        return search.id + ":" + search.page + ":" + search.term + ":" + search.client.user
            + ":" + search.client.getVersion() + ":" + tag;
    }

    public static class Submission {
        @FormParam("name") public String name;
        @FormParam("count") @DefaultValue("1") public int count;
    }

    public static class Envelope {
        @BeanParam public Submission data;
        @QueryParam("name") public String query;
    }

    @POST @Path("bean/form") @Consumes("application/x-www-form-urlencoded")
    public String submit(@BeanParam Envelope envelope) {
        return envelope.query + ":" + envelope.data.name + ":" + envelope.data.count;
    }

    public static class Options {
        final String language;
        public Options(@QueryParam("lang") @DefaultValue("en") String language) {
            this.language = language;
        }
    }

    public static class BaseRequest {
        @CookieParam("user") @DefaultValue("guest") public String user;
    }

    @Path("injected/{id}") @Produces("text/plain")
    public static class Injected extends BaseRequest {
        private final long id;
        private final int version;
        @BeanParam public Options options;
        @QueryParam("page") @DefaultValue("1") public int page;
        private String tag;

        public Injected() { id = -1; version = -1; }
        public Injected(@PathParam("id") long id, @HeaderParam("X-Version") @DefaultValue("2") int version) {
            this.id = id;
            this.version = version;
        }
        @HeaderParam("X-Tag") @DefaultValue("empty")
        public void setTag(String tag) { this.tag = id + "-" + tag; }
        public String getTag() { return tag; }

        @GET public String read(@QueryParam("extra") String extra) {
            return id + ":" + version + ":" + user + ":" + options.language + ":" + page + ":" + tag + ":" + extra;
        }
    }

    @Path("submit") @Produces("text/plain")
    public static class Submit {
        private final Submission data;
        public Submit(@BeanParam Submission data) { this.data = data; }
        @POST @Consumes("application/x-www-form-urlencoded")
        public String read() { return data.name + ":" + data.count; }
    }

    private int calls;

    @POST @Path("form") @Consumes("application/x-www-form-urlencoded")
    public String form(@QueryParam("name") String query,
                       @FormParam("name") String name, @FormParam("count") @DefaultValue("1") int count,
                       @CookieParam("user") @DefaultValue("anon") String user) {
        return query + ":" + name + ":" + count + ":" + user;
    }

    @Path("many-ctor") @Produces("text/plain")
    public static class MultipleConstructor {
        private final List<Long> ids;
        public MultipleConstructor(@QueryParam("id") List<Long> ids) { this.ids = ids; }
        @GET public String read() { return ids.toString(); }
    }

    @GET @Path("many-cookies")
    public String cookies(@CookieParam("key") List<String> keys) { return keys.toString(); }

    public static class MatrixOptions {
        @MatrixParam("rev") @DefaultValue("1") public int revision;
        @MatrixParam("tag") public List<String> tags;
    }

    @GET @Path("matrix/{item}")
    public String matrix(@PathParam("item") String item, @BeanParam MatrixOptions options,
                         @MatrixParam("tag") String first, @MatrixParam("flag") String flag,
                         @QueryParam("tag") String query) {
        return item + ":" + options.revision + ":" + options.tags + ":" + first + ":" + flag + ":" + query;
    }

    @Encoded @GET @Path("wire-segment/{id}")
    public String wireSegment(@PathParam("id") String id, @QueryParam("q") String q) {
        return id + ":" + q;
    }

    @GET @Path("wire-expression/{prefix:.+}-{id:.+}-end")
    public String wireExpression(@Encoded @PathParam("id") String raw, @PathParam("id") String decoded) {
        return raw + ":" + decoded;
    }

    @POST @Path("wire-form") @Consumes("application/x-www-form-urlencoded")
    public String wireForm(@Encoded @FormParam("s") List<String> raw, @FormParam("s") String decoded) {
        return raw + ":" + decoded;
    }

    @GET @Path("raw")
    public String encoded(@Encoded @MatrixParam("tag") List<String> matrix,
                          @Encoded @MatrixParam("name") String name,
                          @Encoded @QueryParam("q") List<String> query,
                          @Encoded @QueryParam("value") String value) {
        return matrix + ":" + name + ":" + query + ":" + value;
    }

    @GET @Path("many/{id}")
    public String many(@PathParam("id") List<Integer> id,
                       @QueryParam("tag") List<String> tags,
                       @QueryParam("n") @DefaultValue("7") SortedSet<Integer> numbers,
                       @QueryParam("tag") Set<String> unique,
                       @HeaderParam("X-Count") List<Integer> counts) {
        return id.get(0) + ":" + tags + ":" + unique.size() + ":" + numbers + ":" + counts;
    }

    public static class Multiple {
        @QueryParam("label") public List<Label> labels;
        List<Cover> covers;
        @QueryParam("cover") public void setCovers(List<Cover> covers) { this.covers = covers; }
    }

    @GET @Path("many-bean")
    public String multipleBean(@BeanParam Multiple values) {
        String text = "";
        for (Label label : values.labels) text += label.text + "/";
        return text + values.covers;
    }

    @POST @Path("many-form") @Consumes("application/x-www-form-urlencoded")
    public String multipleForm(@FormParam("n") List<Integer> numbers,
                               @QueryParam("n") List<String> query) {
        return query + ":" + numbers;
    }

    @GET @Path("many-immutable")
    public String immutable(@QueryParam("n") List<Integer> numbers) {
        try {
            numbers.add(10);
            return "mutable";
        } catch (UnsupportedOperationException expected) {
            return "immutable";
        }
    }

    @GET @Path("cookie")
    public String cookie(@CookieParam("user") String user,
                         @CookieParam("id") @DefaultValue("2") int id) {
        return user + ":" + id;
    }

    public enum Cover { PAPER, HARD }
    public enum Format {
        PRINT, DIGITAL;
        public static Format fromString(String input) {
            if ("pdf".equals(input)) return DIGITAL;
            throw new IllegalArgumentException(input);
        }
    }
    public static class Label {
        public final String text;
        public Label(String input) {
            if ("invalid".equals(input)) throw new IllegalArgumentException(input);
            text = "label-" + input;
        }
    }
    @GET @Path("label/{input}")
    public String label(@PathParam("input") Label label) { return label.text; }

    public static class Author {
        public final String name;
        private Author(String input) {
            name = "ctor-" + input;
        }
        public static Author valueOf(String input) { return new Author("factory-" + input); }
    }
    public static class Shelf {
        public final String id;
        private Shelf(String id) { this.id = id; }
        public static Shelf valueOf(String input) { return new Shelf("value-" + input); }
        public static Shelf fromString(String input) { return new Shelf("from-" + input); }
    }
    public static class Edition {
        public final int number;
        private Edition(int number) { this.number = number; }
        public static Edition fromString(String input) {
            return new Edition(Integer.parseInt(input));
        }
    }

    @GET @Path("uuid/{value}")
    public String uuid(@PathParam("value") java.util.UUID id) { return id.toString(); }

    @GET @Path("custom/{author}")
    public String custom(@PathParam("author") Author author,
                         @QueryParam("shelf") Shelf shelf, @QueryParam("cover") @DefaultValue("PAPER") Cover cover,
                         @QueryParam("format") Format format,
                         @HeaderParam("X-Edition") @DefaultValue("2") Edition edition) {
        return author.name + ":" + (shelf == null ? "missing" : shelf.id)
            + ":" + cover + ":" + format + ":" + edition.number;
    }

    @GET
    public String list(@QueryParam("q") @DefaultValue("all") String query) {
        return query + ":" + ++calls;
    }

    @Path("collections/{collection}")
    @Produces("text/plain")
    public static class CollectionItems {
        @PathParam("collection") public String collection;

        @GET @Path("items/{item}")
        public String item(@PathParam("item") int item) {
            return collection + ":" + item;
        }

        @GET @Path("items/{item}") @Produces("application/json")
        public String itemJson(@PathParam("item") int item) {
            return "[" + item + "]";
        }

        @GET @Path("items/latest")
        public String latest() { return "latest:" + collection; }

        @GET @Path("authors/{author}/books/{book}")
        public String author(@PathParam("book") String book, @PathParam("author") String author) {
            return collection + ":" + author + ":" + book;
        }

        @GET @Path("{section}")
        public String section(@PathParam("section") String section) {
            return collection + "/" + section;
        }
    }

    @GET @Path("java-pattern/{word:(?=ab)[a-z]{3}}/{pair:(?<rest1>[a-z])\\k<rest1>}/{tail}")
    public String javaPattern(@PathParam("word") String word, @PathParam("pair") String pair,
                              @PathParam("tail") String tail) {
        return word + ":" + pair + ":" + tail;
    }

    @GET @Path("codes/{id:[0-9]{2,4}}")
    public String numeric(@PathParam("id") int id) { return "number:" + id; }

    @GET @Path("number/{id: [0-9]{2,4}}")
    public String number(@PathParam("id") int id) { return numeric(id); }

    @GET @Path("codes/{code}")
    public String other(@PathParam("code") String code) { return "other:" + code; }

    @GET @Path("codes/{region:(eu|us)}/{year:\\d{4}}-{month:\\d{2}}.txt")
    public String report(@PathParam("month") String month, @PathParam("region") String region,
                         @PathParam("year") int year) {
        return region + ":" + year + ":" + month;
    }

    @GET @Path("files/{name:.+}/info")
    public String file(@PathParam("name") String name) { return "file:" + name; }

    @GET @Path("edition/v{version}/part-{part}")
    public String part(@PathParam("part") int part, @PathParam("version") String version) {
        return version + ":" + part;
    }

    @GET @Path("/{id}")
    public String read(@PathParam("id") String id,
                       @HeaderParam("X-Reader") @DefaultValue("guest") String user,
                       @QueryParam("page") @DefaultValue("1") String page) {
        return id + "/" + user + "/" + page;
    }

    @POST @Path("/{id}")
    public String edit(@PathParam("id") String id) {
        return "edit " + id;
    }

    @DELETE @Path("/{id}")
    public void remove(@PathParam("id") String id) {}

    @PUT @Path("/{id}") @Consumes({"text/*", "application/json"})
    public String update(@PathParam("id") String id, @QueryParam("mode") String mode, String body) {
        return id + ":" + mode + ":" + body;
    }

    @POST @Path("echo")
    public String echo(String body) { return "[" + body + "]"; }

    @POST @Path("binary") @Consumes("application/octet-stream") @Produces("application/octet-stream")
    public byte[] binary(byte[] bytes) { return bytes; }

    @POST @Path("json") @Consumes("application/json") @Produces("application/json")
    public JsonObject json(JsonObject book) {
        return Json.createObjectBuilder().add("title", book.getString("title"))
                .add("next", book.getInt("page") + 1).build();
    }

    @POST @Path("array") @Consumes("application/json") @Produces("application/json")
    public JsonArray array(JsonArray books) {
        return Json.createArrayBuilder().add(books.get(1)).add(books.get(0)).build();
    }

    @POST @Path("structure") @Consumes("application/json") @Produces("application/json")
    public JsonStructure structure(JsonStructure input) { return input; }

    @POST @Path("value") @Consumes("application/json") @Produces("application/json")
    public JsonValue scalar(JsonValue input) { return input; }

    @GET @Path("numbers/{id}")
    public String numbers(@PathParam("id") long id, @QueryParam("page") int page,
                          @QueryParam("visible") boolean visible,
                          @HeaderParam("X-Count") @DefaultValue("17") short count,
                          @QueryParam("small") Byte small, @HeaderParam("X-Id") Long other) {
        return id + ":" + page + ":" + visible + ":" + count + ":" + small + ":" + other;
    }

    @POST @Path("mixed")
    public String mixed(@QueryParam("b") byte b, @HeaderParam("X-Flag") Boolean flag,
                        @QueryParam("s") Short s, @QueryParam("d") Double d,
                        @QueryParam("f") Float f, String text) {
        return b + ":" + flag + ":" + s + ":" + d + ":" + f + ":" + text;
    }

    @GET @Path("decimal")
    public String decimal(@QueryParam("ratio") double ratio, @QueryParam("fraction") float fraction,
                          @QueryParam("limit") @DefaultValue("23") Integer limit,
                          @QueryParam("letter") char letter, @QueryParam("opt") Character opt) {
        return ratio + ":" + fraction + ":" + limit + ":" + (int) letter + ":" + opt;
    }

    @GET @Path("format") @Produces("application/json")
    public JsonObject asJson() { return Json.createObjectBuilder().add("format", "json").build(); }

    @GET @Path("format") @Produces("text/plain")
    public String asText() { return "plain"; }

    @POST @Path("convert") @Consumes("text/*") @Produces("text/plain")
    public String generic(String input) { return "generic:" + input; }

    @POST @Path("convert") @Consumes("text/plain") @Produces("text/plain")
    public String exact(String input) { return "exact:" + input; }

    @POST @Path("convert") @Consumes("text/plain") @Produces("application/json")
    public JsonObject convert(String input) {
        return Json.createObjectBuilder().add("converted", input).build();
    }

    @POST @Path("convert") @Consumes("application/json") @Produces("text/plain")
    public String convert(JsonObject input) { return "json:" + input.getString("title"); }

    private static int selections;

    @GET @Path("choice") @Produces({"text/plain", "application/json", "text/html"})
    public String choice() {
        return Integer.toString(++selections);
    }

    @GET @Path("weighted") @Produces({"text/plain;qs=0.4", "application/json;qs=0.9"})
    public String weighted() { return "42"; }

    @GET @Path("wildcard") @Produces("text/*")
    public String wildcard() { return "text"; }

    @GET @Path("missing")
    public String empty() { return null; }
}
