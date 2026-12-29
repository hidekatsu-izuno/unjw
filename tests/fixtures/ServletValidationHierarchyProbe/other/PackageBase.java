package other;

import jakarta.validation.constraints.NotNull;

public class PackageBase {
    @NotNull String separate(String value) { throw new AssertionError("not inherited"); }
    @NotNull protected String visible(String value) { return value; }
}
