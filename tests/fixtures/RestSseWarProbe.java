import jakarta.ws.rs.*;
import jakarta.ws.rs.core.*;
import jakarta.ws.rs.sse.*;
import jakarta.servlet.*;
import jakarta.servlet.annotation.WebFilter;
import jakarta.servlet.http.*;
import java.io.IOException;
import java.util.concurrent.CompletionException;

@Path("feed")
public class RestSseWarProbe {
    private static SseEventSink pending;
    private static Sse service;
    private static int opened;

    @GET @Produces(MediaType.SERVER_SENT_EVENTS)
    public void open(@Context SseEventSink sink, @Context Sse sse) {
        pending=sink;
        service=sse;
        opened++;
        sink.send(sse.newEvent("ready")).toCompletableFuture().join();
    }

    @GET @Path("later") @Produces(MediaType.SERVER_SENT_EVENTS)
    public void later(@Context SseEventSink sink, @Context Sse sse) {
        pending=sink;
        service=sse;
    }

    @GET @Path("publish")
    public String publish() throws IOException {
        pending.send(service.newEvent("notice","hello")).toCompletableFuture().join();
        pending.close();
        return "sent "+opened;
    }

    @GET @Path("overflow")
    public String overflow() {
        try {
            pending.send(service.newEvent("x".repeat(2097153))).toCompletableFuture().join();
            return "unexpected";
        } catch (CompletionException expected) {
            return "closed="+pending.isClosed();
        }
    }

    @WebFilter("/api/feed")
    public static class Wrapper implements Filter {
        public void doFilter(ServletRequest req, ServletResponse res, FilterChain chain)
                throws IOException, ServletException {
            HttpServletResponse http=(HttpServletResponse) res;
            http.setHeader("X-Filter","seen");
            if ("yes".equals(req.getParameter("wrap"))) {
                chain.doFilter(req,new HttpServletResponseWrapper(http));
            } else {
                chain.doFilter(req,res);
            }
        }
    }
}
