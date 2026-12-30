import jakarta.servlet.annotation.WebServlet;
import jakarta.servlet.http.*;
import jakarta.validation.Validation;
import jakarta.validation.ValidationException;
import jakarta.validation.spi.BootstrapState;
import java.io.IOException;
import java.util.List;

@WebServlet("/provider")
public class ServletValidationSpiProbe extends HttpServlet {
    static final class Inspector extends ValidationSpiProbe.Provider {
        @Override public ValidationSpiProbe.Config createSpecializedConfiguration(BootstrapState state) {
            // byProvider alone can call a public constructor without reading the service file.
            // Inspect discovery independently, without assuming the default provider order.
            for (var provider : state.getDefaultValidationProviderResolver().getValidationProviders()) {
                if (provider.getClass() == ValidationSpiProbe.Provider.class)
                    return new ValidationSpiProbe.Config((ValidationSpiProbe.Provider) provider);
            }
            throw new AssertionError("missing WEB-INF/lib service");
        }
    }

    static String check() {
        var resolver = new ValidationSpiProbe.Resolver();
        var selected = Validation.byProvider(ValidationSpiProbe.Selected.class)
                .providerResolver(resolver).configure();
        if (selected.owner != resolver.second) throw new AssertionError("resolver ignored");

        var service = Validation.byProvider(Inspector.class)
                .providerResolver(() -> List.of(new Inspector())).configure();
        try {
            // The class exists in WEB-INF/lib, but it has no service registration.
            Validation.byProvider(ValidationSpiProbe.Selected.class)
                    .providerResolver(() -> List.of(service.owner)).configure();
            throw new AssertionError("unregistered provider selected");
        } catch (ValidationException expected) {
            return selected.owner.name + "/" + service.owner.name + "/" + expected.getClass().getSimpleName();
        }
    }

    public static void main(String[] args) {
        System.out.println(check());
        System.out.println(check());
    }

    @Override protected void doGet(HttpServletRequest req, HttpServletResponse res) throws IOException {
        res.getWriter().println(check());
    }
}
