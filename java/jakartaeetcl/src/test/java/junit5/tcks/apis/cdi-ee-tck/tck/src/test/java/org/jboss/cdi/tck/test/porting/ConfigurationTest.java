/*
 * Copyright 2024, Red Hat, Inc., and individual contributors
 * by the @authors tag. See the copyright.txt in the distribution for a
 * full listing of individual contributors.
 *
 * Licensed under the Apache License, Version 2.0 (the "License");
 * you may not use this file except in compliance with the License.
 * You may obtain a copy of the License at
 * http://www.apache.org/licenses/LICENSE-2.0
 * Unless required by applicable law or agreed to in writing, software
 * distributed under the License is distributed on an "AS IS" BASIS,
 * WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
 * See the License for the specific language governing permissions and
 * limitations under the License.
 */
package org.jboss.cdi.tck.test.porting;

import org.jboss.cdi.tck.api.Configuration;
import org.jboss.cdi.tck.impl.ConfigurationFactory;
import org.junit.jupiter.api.Assertions;


/**
 * Validate that the CDI {@link Configuration} can be loaded and has the expected values
 * as defined in the pom.xml surefire plugin configuration and META-INF/cdi-tck.properties.
 */
public class ConfigurationTest {
    @org.junit.jupiter.api.Test
    public void testCDIConfigurtion() {
        Configuration config = ConfigurationFactory.get();
        Assertions.assertEquals(Boolean.FALSE, config.getCoreMode());
        Assertions.assertEquals("target/dependency/lib", config.getLibraryDirectory());
        Assertions.assertEquals("java:jboss/datasources/ExampleDS", config.getTestDataSource());
        Assertions.assertEquals(100, config.getTestTimeoutFactor());
        Assertions.assertEquals("java:/ConnectionFactory", config.getTestJmsConnectionFactory());
        Assertions.assertEquals("java:/queue/test", config.getTestJmsQueue());
        Assertions.assertEquals("java:/topic/test", config.getTestJmsTopic());

        Assertions.assertTrue(config.getBeans() instanceof org.jboss.cdi.tck.test.porting.DummyBeans);
        Assertions.assertTrue(config.getContexts() instanceof org.jboss.cdi.tck.test.porting.DummyContexts);
        Assertions.assertTrue(config.getContextuals() instanceof org.jboss.cdi.tck.test.porting.DummyContextuals);
        Assertions.assertTrue(config.getCreationalContexts() instanceof org.jboss.cdi.tck.test.porting.DummyCreationalContexts);
        Assertions.assertTrue(config.getEl() instanceof org.jboss.cdi.tck.test.porting.DummyEL);
    }
}
