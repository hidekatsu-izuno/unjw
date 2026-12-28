import jakarta.ws.rs.core.Response;
import jakarta.ws.rs.core.EntityTag;
import jakarta.ws.rs.core.Response.Status;
import jakarta.ws.rs.core.Response.Status.Family;
import java.net.URI;

public class RestResponseProbe {
    static final class Unrelated {
        public String toString() { throw new AssertionError("unrelated header formatted"); }
    }

    static void checkHeaders() {
        Response response = Response.ok().header("X-Count", 1).header("x-count", 2).build();
        if (response.getHeaders().size() != 1
                || !Integer.valueOf(1).equals(response.getHeaders().getFirst("X-COUNT"))
                || !"1".equals(response.getStringHeaders().getFirst("x-COUNT"))
                || !"1,2".equals(response.getHeaderString("x-Count"))) throw new AssertionError("merged");
        Response copied = Response.fromResponse(response).header("X-COUNT", 3).build();
        response.getHeaders().putSingle("x-COUNT", 4);
        if (!"1,2,3".equals(copied.getHeaderString("X-count"))
                || !"4".equals(response.getHeaderString("X-COUNT"))) throw new AssertionError("copy");
        response.getHeaders().putSingle("Other", new Unrelated());
        if (!"4".equals(response.getHeaderString("X-Count"))
                || response.getHeaderString("missing") != null) throw new AssertionError("lookup");
        response.getHeaders().remove("x-coUNT");
        if (response.getHeaderString("X-count") != null) throw new AssertionError("remove");
    }

    public static void main(String[] args) {
        if (args.length > 0) checkHeaders();
        for (Status value : Status.values()) {
            int code = value.getStatusCode();
            if (Status.fromStatusCode(code) != value || value.toEnum() != value
                    || Status.valueOf(value.name()) != value || Family.familyOf(code) != value.getFamily()) {
                throw new AssertionError(value);
            }
            System.out.println(code + " " + value.getFamily() + " " + value.getReasonPhrase());
        }
        System.out.println(Status.fromStatusCode(499) == null);
        System.out.println(Family.familyOf(99) + ":" + Family.familyOf(101));
        Response.ResponseBuilder builder = Response.ok("body").header("X-Count", 15).header("X-Label", "initial");
        Response.ResponseBuilder other = builder.clone().status(Status.CREATED);
        Response original = builder.build();

        System.out.println(original.getStatus() + ":" + original.hasEntity() + ":" + original.getEntity());
        System.out.println(original.getHeaderString("x-count") + ":" + original.getHeaderString("X-Label"));
        Response created = other.header("X-Label", "next").build();
        // A copied builder must not mutate the original header list. Jersey
        // shares that list, so verify isolation on the guest independently.
        if (args.length > 0 && !"initial".equals(original.getHeaderString("X-Label"))) {
            throw new AssertionError("shared headers");
        }
        System.out.println(created.getStatusInfo().getReasonPhrase() + ":" + created.getHeaders().get("X-Label").size());
        System.out.println(builder.build().getStatus());
        Response copy = Response.fromResponse(original).entity("copy").build();
        System.out.println(copy.getEntity() + ":" + copy.getHeaders().getFirst("X-Count"));
        Response redirect = Response.seeOther(URI.create("https://example.org/resource")).build();
        System.out.println(redirect.getStatus() + ":" + redirect.getLocation());
        Response custom = Response.status(499, "Custom").allow("GET", "HEAD").build();
        System.out.println(custom.getStatus() + ":" + custom.getStatusInfo().getFamily() + ":" + custom.getStatusInfo().getReasonPhrase());
        System.out.println(custom.getAllowedMethods().contains("GET") + ":" + custom.getAllowedMethods().size());
        // Jersey accepts 600. Exercise the Jakarta 100..599 contract on unjw.
        if (args.length > 0) try {
            Response.status(600);
            throw new AssertionError();
        } catch (IllegalArgumentException expected) {
            // The required IllegalArgumentException was raised.
        }
        EntityTag weak = EntityTag.valueOf("W/\"token\"");
        System.out.println(weak.getValue() + ":" + weak.isWeak() + ":" + weak.equals(new EntityTag("token", true)));
        System.out.println(Response.notModified(weak).build().getHeaderString("ETag"));
        EntityTag strong = Response.ok().tag("token").build().getEntityTag();
        System.out.println(strong + ":" + weak.equals(strong) + ":" + strong.hashCode());
        original.close();
        System.out.println(original.isClosed());
    }
}
