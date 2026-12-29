package example;

import jakarta.validation.constraints.NotNull;
import jakarta.validation.constraints.Size;
import jakarta.validation.executable.ValidateOnExecution;
import static jakarta.validation.executable.ExecutableType.*;
import jakarta.ws.rs.*;

@ValidateOnExecution(type=ALL)
public abstract class ExecutionBase {
    public abstract String parent(@NotNull String q);

    @ValidateOnExecution(type=NONE)
    public abstract String disabled(@NotNull String q);

    public abstract static class Middle extends ExecutionBase {}

    // javac emits the erased bridge in ValidationHierarchy, which
    // introduces the generic contract but inherits this implementation.
    public String forwarded(String q) { return q == null ? "ok" : q; }
    public String forwarded(Integer unrelated) { throw new AssertionError("overload"); }

    @GET @Path("inherited") @Size(min=4)
    public String inherited() { return "ok"; }
}
