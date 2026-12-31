// SPDX-License-Identifier: Apache-2.0
package others;

import java.util.*;
import jakarta.enterprise.inject.spi.*;
import org.jboss.weld.bootstrap.WeldBootstrap;
import org.jboss.weld.bootstrap.api.*;
import org.jboss.weld.bootstrap.api.helpers.SimpleServiceRegistry;
import org.jboss.weld.bootstrap.spi.*;
import org.jboss.weld.bootstrap.spi.helpers.MetadataImpl;
import org.jboss.weld.ejb.spi.EjbDescriptor;

final class CdiDeployment implements Deployment, AutoCloseable {
    private final WeldBootstrap bootstrap = new WeldBootstrap();
    private final ServiceRegistry services = new SimpleServiceRegistry();
    private final List<Metadata<Extension>> extensions;
    private final BeanDeploymentArchive archive;
    final BeanManager manager;

    CdiDeployment(Extension extension, Class<?>... classes) {
        this(extension, null, List.of(), classes);
    }

    CdiDeployment(Extension extension, org.jboss.weld.ejb.spi.EjbServices ejbs,
                  List<EjbDescriptor<?>> descriptors, Class<?>... classes) {
        if (ejbs != null) services.add(org.jboss.weld.ejb.spi.EjbServices.class, ejbs);
        extensions = List.of(MetadataImpl.from(extension));
        archive = new BeanDeploymentArchive() {
            private final ServiceRegistry local = new SimpleServiceRegistry();
            public Collection<BeanDeploymentArchive> getBeanDeploymentArchives() { return List.of(); }
            public Collection<String> getBeanClasses() { return Arrays.stream(classes).map(Class::getName).toList(); }
            public BeansXml getBeansXml() { return BeansXml.EMPTY_BEANS_XML; }
            public Collection<EjbDescriptor<?>> getEjbs() { return descriptors; }
            public ServiceRegistry getServices() { return local; }
            public String getId() { return "others"; }
        };
        bootstrap.startExtensions(extensions);
        bootstrap.startContainer("others-" + UUID.randomUUID(), Environments.SE, this);
        try {
            bootstrap.startInitialization().deployBeans().validateBeans().endInitialization();
            manager = bootstrap.getManager(archive);
        } catch (RuntimeException | Error failure) {
            close();
            throw failure;
        }
    }

    public Collection<BeanDeploymentArchive> getBeanDeploymentArchives() { return List.of(archive); }
    public BeanDeploymentArchive loadBeanDeploymentArchive(Class<?> type) { return archive; }
    public ServiceRegistry getServices() { return services; }
    public Iterable<Metadata<Extension>> getExtensions() { return extensions; }
    public void close() { bootstrap.shutdown(); }
}
