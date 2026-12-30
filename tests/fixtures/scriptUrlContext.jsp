<%@ page contentType="text/plain;charset=UTF-8" session="false" %><%@ taglib prefix="c" uri="jakarta.tags.core" %><c:catch var="badContext"><c:url context="bad" value="/ok"/></c:catch>context=<%= pageContext.getAttribute("badContext").getClass().getName() %>
<c:catch var="badPath"><c:url context="/ok" value="relative"/></c:catch>path=<%= pageContext.getAttribute("badPath").getClass().getName() %>
<c:catch var="badRedirect"><c:redirect context="bad" url="/ok"/></c:catch>redirect=<%= pageContext.getAttribute("badRedirect").getClass().getName() %>
committed=<%= response.isCommitted() %>
