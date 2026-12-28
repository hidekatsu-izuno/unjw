import jakarta.ws.rs.*;
import jakarta.ws.rs.core.*;
import java.util.*;

public class RestMultipartServerProbe extends Application {
    static SeBootstrap.Instance live;
    public Set<Class<?>> getClasses() { return Set.of(Upload.class); }
    @Path("upload")
    public static class Upload {
        @POST
        @Consumes(MediaType.MULTIPART_FORM_DATA)
        @Produces(MediaType.MULTIPART_FORM_DATA)
        public Response upload(List<EntityPart> parts) {
            if (parts.size()!=2 || !parts.get(1).getName().equals("file"))
                return Response.status(409).build();
            return Response.ok(parts, MediaType.MULTIPART_FORM_DATA_TYPE).build();
        }
        @POST @Path("list")
        @Consumes(MediaType.MULTIPART_FORM_DATA)
        @Produces(MediaType.MULTIPART_FORM_DATA)
        public List<EntityPart> list(List<EntityPart> parts) { return parts; }
        @POST @Path("named")
        @Consumes(MediaType.MULTIPART_FORM_DATA)
        public String named(@FormParam("txt") String text,
                            @FormParam("raw") java.io.InputStream raw,
                            @FormParam("file") EntityPart file,
                            @FormParam("missing") @DefaultValue("absent") String missing) throws Exception {
            return text + ":" + raw.read() + ":" + file.getFileName().get() + ":" + missing;
        }
        @POST @Path("form")
        @Consumes(MediaType.APPLICATION_FORM_URLENCODED)
        public String form(@FormParam("txt") String text,
                           @FormParam("missing") @DefaultValue("-") String missing) {
            return text + ":" + missing;
        }
        @GET @Path("stop") public String stop() {
            live.stop().toCompletableFuture().join();
            return "stopped";
        }
    }
    public static void main(String[] args) {
        var config=SeBootstrap.Configuration.builder().host("127.0.0.1").port(0)
            .rootPath("/api").property("unjw.rest.maxRequestBytes",1024).build();
        live=SeBootstrap.start(new RestMultipartServerProbe(),config).toCompletableFuture().join();
        System.out.println(live.configuration().port());
        System.out.flush();
    }
}
