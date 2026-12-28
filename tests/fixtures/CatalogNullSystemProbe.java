import java.nio.file.*;
import javax.xml.catalog.*;

public class CatalogNullSystemProbe {
    public static void main(String[] args) throws Exception {
        Path catalog = Path.of("null-system.xml");
        Files.writeString(catalog, "<catalog xmlns='urn:oasis:names:tc:entity:xmlns:xml:catalog' prefer='system'>"
                + "<public publicId='-//Local//EN' uri='https://example.org/public'/>"
                + "<system systemId='urn:test' uri='https://example.org/system'/></catalog>");
        for (String mode : new String[]{"continue", "ignore", "strict"}) {
            CatalogFeatures features = CatalogFeatures.builder().with(CatalogFeatures.Feature.RESOLVE, mode).build();
            CatalogResolver resolver = CatalogManager.catalogResolver(features, catalog.toUri());
            String pub = "-//Local//EN";
            if (!"https://example.org/public".equals(
                    resolver.resolveResource(null, null, pub, null, null).getSystemId())) throw new AssertionError();
            if (!"https://example.org/system".equals(
                    resolver.resolveResource(null, null, pub, "urn:test", null).getSystemId())) throw new AssertionError();
            try {
                if (resolver.resolveResource(null, null, null, null, null) != null || mode.equals("strict"))
                    throw new AssertionError(mode);
            } catch (CatalogException ex) {
                if (!mode.equals("strict")) throw ex;
            }
        }
    }
}
