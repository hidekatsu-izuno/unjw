import jakarta.ws.rs.core.*;
import jakarta.ws.rs.ext.RuntimeDelegate;

public class RestBuiltinDelegateProbe {
    static <T> void header(RuntimeDelegate delegate, Class<T> type, String raw) {
        var formatter = delegate.createHeaderDelegate(type);
        System.out.println(formatter.toString(formatter.fromString(raw)));
    }
    public static void main(String[] args) {
        var d = RuntimeDelegate.getInstance();
        System.out.println(d == RuntimeDelegate.getInstance());
        System.out.println(d.createUriBuilder().scheme("https").host("example.org")
                .path("items/{id}").build("a b"));
        var builder = d.createResponseBuilder();
        System.out.println(builder.status(202) == builder);
        System.out.println(builder.entity("body") == builder);
        var response = builder.build();
        System.out.println(response.getStatus() + "/" + response.getEntity());
        response.close();
        System.out.println(d.createLinkBuilder().uri("https://example.org").rel("next").build().getRel());
        var variants = d.createVariantListBuilder();
        var first = variants.mediaTypes(MediaType.TEXT_PLAIN_TYPE, MediaType.APPLICATION_JSON_TYPE)
                .languages(java.util.Locale.ENGLISH, java.util.Locale.JAPANESE)
                .encodings("gzip", "identity").add().encodings("br").build();
        for (var v : first) System.out.println(v.getMediaType()+"/"+v.getLanguage()+"/"+v.getEncoding());
        System.out.println(first.size());
        // Jakarta REST requires build() to reset the builder. Jersey reuses its list.
        var second = variants.languages(java.util.Locale.FRENCH).build();
        if (args.length != 0 && (second.size() != 1 || first.size() != 9
                || !java.util.Locale.FRENCH.equals(second.get(0).getLanguage())
                || !variants.build().isEmpty()))
            throw new AssertionError("variant builder did not reset");
        System.out.println(Variant.encodings("gzip").build().size());
        header(d, MediaType.class, "text/plain");
        header(d, EntityTag.class, "W/\"tag\"");
        header(d, CacheControl.class, "no-cache");
        System.out.println(d.createHeaderDelegate(RestBuiltinDelegateProbe.class) == null);
        RuntimeDelegate.setInstance(null);
        System.out.println(RuntimeDelegate.getInstance() != null);
        RuntimeDelegate.setInstance(d);
        System.out.println(RuntimeDelegate.getInstance() == d);
        header(d, MediaType.class, "application/json");
    }
}
