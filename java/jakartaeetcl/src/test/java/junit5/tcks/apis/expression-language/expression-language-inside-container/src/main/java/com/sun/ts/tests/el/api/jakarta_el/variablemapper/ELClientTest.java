/*
 * Copyright (c) 2009, 2020 Oracle and/or its affiliates and others.
 * All rights reserved.
 *
 * This program and the accompanying materials are made available under the
 * terms of the Eclipse Public License v. 2.0, which is available at
 * http://www.eclipse.org/legal/epl-2.0.
 *
 * This Source Code may also be made available under the following Secondary
 * Licenses when the conditions for such availability set forth in the
 * Eclipse Public License v. 2.0 are satisfied: GNU General Public License,
 * version 2 with the GNU Classpath Exception, which is available at
 * https://www.gnu.org/software/classpath/license.html.
 *
 * SPDX-License-Identifier: EPL-2.0 OR GPL-2.0 WITH Classpath-exception-2.0
 */

/*
 * $Id: $
 */

package com.sun.ts.tests.el.api.jakarta_el.variablemapper;

import jakarta.el.*;
import org.junit.jupiter.api.Tag;
import org.junit.jupiter.api.Test;

import static org.junit.jupiter.api.Assertions.*;

@Tag("el")
@Tag("platform")
@Tag("web")
public class ELClientTest {
    private final ExpressionFactory factory = ExpressionFactory.newInstance();
    private final StandardELContext context = new StandardELContext(factory);

    // EL:JAVADOC:37, EL:JAVADOC:116, EL:JAVADOC:117
    @Test
    void variableMapperTest() {
        VariableMapper mapper = context.getVariableMapper();
        assertNull(mapper.resolveVariable("foo"));
        ValueExpression expression = factory.createValueExpression(context, "${bar}", String.class);
        assertNull(mapper.setVariable("foo", expression));
        assertEquals(expression, mapper.resolveVariable("foo"));
        assertEquals(expression, mapper.setVariable("foo", null));
        assertNull(mapper.resolveVariable("foo"));
    }
}
