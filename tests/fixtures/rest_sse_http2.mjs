// All requests share a single h2c connection. Failure of one event stream
// must not prevent a new subscription or publishing to a sibling stream.
import { connect } from "node:http2";
import { once } from "node:events";
import assert from "node:assert/strict";

const client = connect("http://127.0.0.1:" + process.argv[2]);
async function open(suffix) {
    const stream = client.request({":path": "/api/feed" + suffix});
    stream.end();
    const [headers] = await once(stream, "response");
    assert.equal(headers[":status"], 200);
    return stream;
}
async function text(stream) {
    let result = "";
    for await (const chunk of stream) result += chunk.toString();
    return result;
}
try {
    const failed = await open("");
    // A peer can observe END_STREAM or a stream reset. In either case
    // the server-side stage must fail and the connection must stay usable.
    const closed = new Promise(resolve => failed.once("close", resolve));
    failed.on("error", error => assert.equal(error.code, "ERR_HTTP2_STREAM_ERROR"));
    let received = "";
    failed.on("data", bytes => { received += bytes.toString(); });
    assert.equal(await text(await open("/overflow")), "closed=true");
    await closed;
    assert.equal(received, "data: ready\n\n");
    assert.ok(!client.closed && !client.destroyed);
    console.log("Closed overflowing stream", failed.rstCode);
    const active = text(await open("/later"));
    assert.equal(await text(await open("/publish")), "sent 3");
    assert.equal(await active, "event: notice\ndata: hello\n\n");
    console.log("PASS HTTP/2 SSE failure isolated to one stream");
} finally {
    client.destroy();
}
