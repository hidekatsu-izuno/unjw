<%@ page contentType="text/plain;charset=UTF-8" session="false" %><%@ taglib prefix="f" uri="jakarta.tags.functions" %><%@ taglib prefix="c" uri="jakarta.tags.core" %>${f:length(param.x)}|${f:trim(param.x)}|${f:toUpperCase(param.x)}|${f:toLowerCase(param.x)}
${f:contains(param.x, 'abc')}|${f:containsIgnoreCase(param.x, 'aBc')}|${f:startsWith(param.x, 'a')}|${f:endsWith(param.x, 'b')}|${f:indexOf(param.x, 'b')}
${f:substringBefore(param.x, ',')}|${f:substringAfter(param.x, ',')}|${f:substringAfter(param.x, '')}|${f:substringBefore(param.x, '')}
${f:substring(param.x, -1, 999)}|${f:substring(param.x, 4, 2)}|${f:substring(param.x, 99, -1)}|${f:substring(param.x, param.start, -1)}
${f:replace(param.x, ',', '(,)')}|${f:replace(param.x, '', 'x')}|${f:escapeXml(f:trim(param.x))}
${f:join(f:split(param.x, ',;'), '|')}|${f:length(f:split(param.x, ',;'))}|${f:join(f:split(param.x, ''), ',')}
<c:out value="${f:toLowerCase(f:trim(param.x))}"/>|${f:replace('x,y', ',', param['a,b'])}|${f:substring('abcd', 1, f:indexOf('abc', 'c'))}
<c:set var="parts" value="${f:split(param.x, ',;')}"/>saved=${empty parts}:${f:length(parts)}:${f:join(parts, '|')}:${parts[0]}:${parts[1]}
direct=${empty f:split(param.x, ',;')}:<c:forEach items="${f:split(param.x, ',;')}" var="item" varStatus="loop">[${loop.index}:${item}:${loop.last}]</c:forEach>
fixed=${f:length('A😀B')}|${f:indexOf('A😀B', 'B')}|${f:substring('A😀B', 1, 3)}|${f:substring('abcd', 3, 1)}|${f:trim('  A  ')}
search=${f:startsWith('abc', '')}|${f:endsWith('世界', '界')}|${f:contains('abc', 'b')}|${f:substringBefore('abc', '')}|${f:substringAfter('abc', '')}|${f:replace('aaaa', 'aa', 'b')}|${f:replace('abc', '', 'z')}
tokens=${f:join(f:split('a😀,b', '😀,'), '/')}|${f:length(f:split('', ','))}|${f:length(f:split(',,,', ','))}
<c:set var="offset" value="${f:indexOf('A😀B', 'B')}"/>offset=${offset + 1}
branch=${f:contains('abc', 'b') ? 'yes' : 1%0}|${f:length(f:split('a,b', ',')) eq 2 ? 'yes' : 1%0}|${f:indexOf('a😀b','b') + 2}
escape=${f:escapeXml('a&<b>😀')}:<c:out value="quote'&amp;"/>:<c:out value="${param.x}" escapeXml="${param.x ne 'abc'}"/>
<c:set var="first" value="${1.8}"/><c:set var="last" value="${4294967299}"/>
range=${f:substring('abcd',first,last)}:${f:substring('abcd',1.8,4294967299)}
<c:catch var="badIndex">${f:substring('abcd','1.8',3)}</c:catch>index=[${badIndex}|${badIndex.cause}]
<c:catch var="badIndex">${f:substring('abcd',1,true)}</c:catch>end=[${badIndex}|${badIndex.cause}]
<c:set var="number" value="${123}"/>
<c:catch var="badLength">${f:length(123)}</c:catch>integer=[${badLength}|${badLength.cause}]
<c:catch var="badLength">${f:length(number)}</c:catch>saved=[${badLength}|${badLength.cause}]
<c:catch var="badLength">${f:length(true)}</c:catch>boolean=[${badLength}|${badLength.cause}]
<c:catch var="badLength">${f:length(f:indexOf('abc','b'))}</c:catch>nested=[${badLength}|${badLength.cause}]
<c:catch var="badJoin">${f:join('abc', ',')}</c:catch>scalar=[${badJoin}|${badJoin.cause}]
<c:catch var="badJoin">${f:join([1,2,3], ',')}</c:catch>list=[${badJoin}|${badJoin.cause}]
<c:catch var="badJoin">${f:join(number, ',')}</c:catch>savedJoin=[${badJoin}|${badJoin.cause}]
joined=[${f:join(null, ',')}:${f:join('', ',')}:${f:join(paramValues.x, ',')}]
lengths=${f:length(null)}:${f:length('123')}:${f:length(paramValues.x)}:${f:length([1,2,3])}
