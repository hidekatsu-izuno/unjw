package com.sun.ts.tests.jsonp.api.patchtests;

import jakarta.servlet.ServletException;
import jakarta.servlet.annotation.WebServlet;
import jakarta.servlet.http.HttpServlet;
import jakarta.servlet.http.HttpServletRequest;
import jakarta.servlet.http.HttpServletResponse;
import java.io.IOException;

@WebServlet("/check")
public class PatchEndpoint extends HttpServlet {
    @Override
    protected void doGet(HttpServletRequest request, HttpServletResponse response)
            throws IOException, ServletException {
        try {
            new PatchCreate().test().eval();
            response.getWriter().write("patch verified");
        } catch (Exception failure) {
            throw new ServletException(failure);
        }
    }
}
