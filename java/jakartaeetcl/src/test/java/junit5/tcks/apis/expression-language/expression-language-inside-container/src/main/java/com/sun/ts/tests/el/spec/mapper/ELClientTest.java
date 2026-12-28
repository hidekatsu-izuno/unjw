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
 * $Id$
 */

package com.sun.ts.tests.el.spec.mapper;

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

    // EL:SPEC:31. A parsed expression keeps its original function binding.
    @Test
    void ELFunctionBindingTest() throws ReflectiveOperationException {
        FunctionMapper mapper = context.getFunctionMapper();
        mapper.mapFunction("Int", "val", Integer.class.getMethod("valueOf", String.class));
        var valid = factory.createValueExpression(context, "${Int:val(10)}", Object.class);
        var invalid = factory.createValueExpression(context, "${Int:val(\"string\")}", Object.class);
        assertEquals(Integer.valueOf(10), (Object) valid.getValue(context));
        mapper.mapFunction("Int", "val", Integer.class.getMethod("toString", int.class));
        assertEquals(Integer.valueOf(10), (Object) valid.getValue(context));
        var failure = assertThrows(ELException.class, () -> invalid.getValue(context));
        assertInstanceOf(NumberFormatException.class, failure.getCause());
    }

    // EL:SPEC:34. Removing the assignment does not alter the resolved expression.
    @Test
    void ELVariableBindingTest() {
        VariableMapper mapper = context.getVariableMapper();
        mapper.setVariable("ten", factory.createValueExpression(context, "#{1e1}", Object.class));
        var expression = mapper.resolveVariable("ten");
        assertEquals(Double.valueOf(10), (Object) expression.getValue(context));
        mapper.setVariable("ten", null);
        assertEquals(Double.valueOf(10), (Object) expression.getValue(context));
    }
}
