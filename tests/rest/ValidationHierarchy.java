package example;

import jakarta.validation.constraints.NotNull;
import jakarta.validation.executable.ValidateOnExecution;
import static jakarta.validation.executable.ExecutableType.*;
import jakarta.ws.rs.*;

@Path("/hierarchy")
@Produces("text/plain")
@ValidateOnExecution(type=NONE)
public class ValidationHierarchy extends ExecutionBase.Middle implements ExecutionChild, ExecutionGeneric<String> {
    @GET @Path("parent")
    public String parent(@QueryParam("q") String q) { return "ok"; }

    @GET @Path("parent-off")
    public String disabled(@QueryParam("q") String q) { return "ok"; }

    @GET @Path("contract")
    public String contract(@QueryParam("q") String q) { return "ok"; }

    @GET @Path("contract-off")
    public String ignored(@QueryParam("q") String q) { return "ok"; }

    @GET @Path("empty")
    public String empty(@QueryParam("q") String q) { return "ok"; }

    @GET @Path("explicit")
    public String explicit(@QueryParam("q") String q) { return "ok"; }

    @GET @Path("overload")
    public String contract(@QueryParam("q") @NotNull Integer q) { return "ok"; }

    @GET @Path("generic")
    public String generic(@QueryParam("q") String q) { return "ok"; }

    @GET @Path("defaults")
    public String defaults(@QueryParam("q") String q) { return "ok"; }

    @GET @Path("invalid") @ValidateOnExecution(type=ALL)
    public String invalid(@QueryParam("q") String q) { return "ok"; }
}

@ValidateOnExecution(type=ALL)
interface ExecutionContract {
    String contract(@NotNull String q);

    @ValidateOnExecution(type=NONE)
    String ignored(@NotNull String q);

    @ValidateOnExecution(type={})
    String empty(@NotNull String q);

    @ValidateOnExecution(type={NONE, NON_GETTER_METHODS})
    String explicit(@NotNull String q);
}

interface ExecutionChild extends ExecutionContract {
    String defaults(@NotNull String q);
    String invalid(@NotNull String q);
}

interface ExecutionGeneric<T> {
    @GET @Path("forwarded")
    @jakarta.validation.constraints.Size(min=3)
    @ValidateOnExecution(type=ALL)
    String forwarded(@QueryParam("q") T input);

    @ValidateOnExecution(type=ALL)
    String generic(@NotNull T q);
}
