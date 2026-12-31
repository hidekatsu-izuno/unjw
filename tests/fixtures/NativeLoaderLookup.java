import java.lang.foreign.SymbolLookup;

// Defined once by the registering loader and once by its sibling.
public class NativeLoaderLookup implements Runnable {
    public void run() {
        System.out.println("visible " + SymbolLookup.loaderLookup().find("probe_errno").isPresent());
    }
}
