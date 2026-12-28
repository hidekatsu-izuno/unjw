#define _GNU_SOURCE
#include <arpa/inet.h>
#include <errno.h>
#include <netinet/in.h>
#include <netinet/tcp.h>
#include <pthread.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <strings.h>
#include <sys/socket.h>
#include <time.h>
#include <unistd.h>

typedef struct {
    uint64_t start, end, first, delay;
    uint16_t port;
} ClientTime;

typedef struct {
    ClientTime *trace;
    const char *host;
    int port;
    const char *path;
    int requests;
    int keep_alive;
    double *latencies_us;
    int completed;
    int errors;
    int reconnects;
    size_t body_bytes;
} WorkerArgs;

static inline uint64_t now_ns(void) {
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return (uint64_t)ts.tv_sec * 1000000000ULL + (uint64_t)ts.tv_nsec;
}

static int connect_tcp(const char *host, int port) {
    int fd = socket(AF_INET, SOCK_STREAM, 0);
    if (fd < 0) return -1;
    int one = 1;
    setsockopt(fd, IPPROTO_TCP, TCP_NODELAY, &one, sizeof(one));
    struct sockaddr_in addr;
    memset(&addr, 0, sizeof(addr));
    addr.sin_family = AF_INET;
    addr.sin_port = htons((uint16_t)port);
    if (inet_pton(AF_INET, host, &addr.sin_addr) != 1) {
        close(fd);
        return -1;
    }
    if (connect(fd, (struct sockaddr *)&addr, sizeof(addr)) != 0) {
        close(fd);
        return -1;
    }
    return fd;
}

static int write_all(int fd, const char *buf, size_t len) {
    size_t off = 0;
    while (off < len) {
        ssize_t n = send(fd, buf + off, len - off, MSG_NOSIGNAL);
        if (n <= 0) {
            if (n < 0 && errno == EINTR) continue;
            return -1;
        }
        off += (size_t)n;
    }
    return 0;
}

typedef struct {
    int fd;
    char buf[65536];
    size_t pos;
    size_t len;
    ClientTime *timing;
} Reader;

// Linux timestamps incoming packets in CLOCK_REALTIME. Use only a
// difference on that clock, keeping the cross-process trace monotonic.
static ssize_t first_read(Reader *r) {
#ifdef __linux__
    union { struct cmsghdr align; char buf[CMSG_SPACE(sizeof(struct timespec))]; } control;
    struct iovec vec = { r->buf + r->len, sizeof(r->buf) - r->len };
    struct msghdr msg = { .msg_iov = &vec, .msg_iovlen = 1,
                          .msg_control = control.buf, .msg_controllen = sizeof(control.buf) };
    ssize_t n = recvmsg(r->fd, &msg, 0);
    if (n <= 0) return n;
    struct timespec now;
    clock_gettime(CLOCK_REALTIME, &now);
    r->timing->first = now_ns();
    for (struct cmsghdr *c = CMSG_FIRSTHDR(&msg); c; c = CMSG_NXTHDR(&msg, c)) {
        if (c->cmsg_level != SOL_SOCKET || c->cmsg_type != SCM_TIMESTAMPNS ||
            c->cmsg_len < CMSG_LEN(sizeof(struct timespec))) continue;
        struct timespec stamp;
        memcpy(&stamp, CMSG_DATA(c), sizeof(stamp));
        int64_t delta = (now.tv_sec - stamp.tv_sec) * 1000000000LL + now.tv_nsec - stamp.tv_nsec;
        if (delta >= 0 && (uint64_t)delta <= r->timing->first - r->timing->start)
            r->timing->delay = (uint64_t)delta;
    }
    return n;
#else
    ssize_t n = recv(r->fd, r->buf + r->len, sizeof(r->buf) - r->len, 0);
    if (n > 0) r->timing->first = now_ns();
    return n;
#endif
}

static int reader_fill(Reader *r) {
    if (r->pos > 0 && r->pos < r->len) {
        memmove(r->buf, r->buf + r->pos, r->len - r->pos);
        r->len -= r->pos;
        r->pos = 0;
    } else if (r->pos == r->len) {
        r->pos = 0;
        r->len = 0;
    }
    if (r->len == sizeof(r->buf)) return -1;
    for (;;) {
        ssize_t n = r->timing && !r->timing->first ? first_read(r)
            : recv(r->fd, r->buf + r->len, sizeof(r->buf) - r->len, 0);
        if (n < 0 && errno == EINTR) continue;
        if (n <= 0) return -1;
        r->len += (size_t)n;
        return 0;
    }
}

static int read_line(Reader *r, char *out, size_t max_len) {
    size_t out_len = 0;
    for (;;) {
        while (r->pos < r->len) {
            char c = r->buf[r->pos++];
            if (c == '\n') {
                if (out_len > 0 && out[out_len - 1] == '\r') out_len--;
                out[out_len] = '\0';
                return 0;
            }
            if (out_len + 1 < max_len) {
                out[out_len++] = c;
            }
        }
        if (reader_fill(r) != 0) return -1;
    }
}

static int skip_bytes(Reader *r, size_t count) {
    while (count > 0) {
        size_t avail = r->len - r->pos;
        if (avail == 0) {
            if (reader_fill(r) != 0) return -1;
            avail = r->len - r->pos;
        }
        size_t take = avail < count ? avail : count;
        r->pos += take;
        count -= take;
    }
    return 0;
}

static int read_response(Reader *r, int *status_out, size_t *body_len_out, int *close_out) {
    char line[4096];
    if (read_line(r, line, sizeof(line)) != 0) return -1;
    int status = 0;
    if (sscanf(line, "HTTP/%*d.%*d %d", &status) != 1) return -1;

    long content_length = -1;
    int chunked = 0;
    int conn_close = 0;
    for (;;) {
        if (read_line(r, line, sizeof(line)) != 0) return -1;
        if (line[0] == '\0') break;
        if (strncasecmp(line, "Content-Length:", 15) == 0) {
            content_length = strtol(line + 15, NULL, 10);
        } else if (strncasecmp(line, "Transfer-Encoding:", 18) == 0) {
            if (strcasestr(line + 18, "chunked") != NULL) chunked = 1;
        } else if (strncasecmp(line, "Connection:", 11) == 0) {
            if (strcasestr(line + 11, "close") != NULL) conn_close = 1;
        }
    }

    size_t body_len = 0;
    if (chunked) {
        for (;;) {
            if (read_line(r, line, sizeof(line)) != 0) return -1;
            unsigned long chunk_size = strtoul(line, NULL, 16);
            if (chunk_size == 0) {
                // Consume trailers until empty line
                for (;;) {
                    if (read_line(r, line, sizeof(line)) != 0) return -1;
                    if (line[0] == '\0') break;
                }
                break;
            }
            if (skip_bytes(r, chunk_size) != 0) return -1;
            if (skip_bytes(r, 2) != 0) return -1; // CRLF
            body_len += chunk_size;
        }
    } else if (content_length >= 0) {
        if (skip_bytes(r, (size_t)content_length) != 0) return -1;
        body_len = (size_t)content_length;
    } else {
        conn_close = 1;
        for (;;) {
            body_len += r->len - r->pos;
            r->pos = r->len;
            if (reader_fill(r) != 0) break;
        }
    }

    *status_out = status;
    *body_len_out = body_len;
    *close_out = conn_close;
    return 0;
}

static void *worker_main(void *arg) {
    WorkerArgs *w = (WorkerArgs *)arg;
    char req[1024];
    int req_len = snprintf(req, sizeof(req),
        "GET %s HTTP/1.1\r\nHost: %s:%d\r\nConnection: %s\r\n\r\n",
        w->path, w->host, w->port, w->keep_alive ? "keep-alive" : "close");

    if (req_len < 0 || (size_t)req_len >= sizeof(req)) {
        w->errors = w->requests;
        return NULL;
    }
    Reader r;
    r.fd = -1;
    r.pos = 0;
    r.len = 0;

    uint16_t port = 0;
    for (int i = 0; i < w->requests; i++) {
        uint64_t t0 = now_ns();
        if (r.fd < 0) {
            port = 0;
            r.fd = connect_tcp(w->host, w->port);
            r.pos = 0;
            r.len = 0;
            if (r.fd < 0) {
                w->errors++;
                continue;
            }
        }
        r.timing = w->trace ? &w->trace[w->completed] : NULL;
        if (r.timing) {
            *r.timing = (ClientTime){.start = t0, .delay = UINT64_MAX};
#ifdef __linux__
            int one = 1;
            if (!port) setsockopt(r.fd, SOL_SOCKET, SO_TIMESTAMPNS, &one, sizeof(one));
#endif
        }
        int ok = 0;
        int status = 0;
        size_t blen = 0;
        int should_close = 0;
        if (write_all(r.fd, req, (size_t)req_len) == 0 &&
            read_response(&r, &status, &blen, &should_close) == 0 &&
            status == 200) {
            ok = 1;
        } else if (w->keep_alive) {
            // Reconnect once if server closed idle keep-alive socket
            close(r.fd);
            port = 0;
            r.fd = connect_tcp(w->host, w->port);
            r.pos = 0;
            r.len = 0;
            w->reconnects++;
            if (r.fd >= 0 &&
                write_all(r.fd, req, (size_t)req_len) == 0 &&
                read_response(&r, &status, &blen, &should_close) == 0 &&
                status == 200) {
                ok = 1;
            }
        }
        uint64_t t1 = now_ns();
        if (ok) {
            if (w->trace) {
                // No pipelining. Record the local port once per connection,
                // outside the timed send/receive interval.
                if (!port) {
                    struct sockaddr_in local;
                    socklen_t n = sizeof(local);
                    if (getsockname(r.fd, (struct sockaddr *)&local, &n) != 0) {
                        w->errors++;
                        close(r.fd);
                        return NULL;
                    }
                    port = ntohs(local.sin_port);
                }
                r.timing->port = port;
                r.timing->end = t1;
            }
            w->latencies_us[w->completed++] = (double)(t1 - t0) / 1000.0;
            w->body_bytes = blen;
        } else {
            w->errors++;
            if (r.fd >= 0) {
                close(r.fd);
                r.fd = -1;
            }
        }
        if (!w->keep_alive || should_close) {
            if (r.fd >= 0) {
                close(r.fd);
                r.fd = -1;
            }
        }
    }
    if (r.fd >= 0) close(r.fd);
    return NULL;
}

static int cmp_double(const void *a, const void *b) {
    double da = *(const double *)a;
    double db = *(const double *)b;
    return (da > db) - (da < db);
}

static double percentile(const double *sorted, int n, double p) {
    if (n == 0) return 0.0;
    double idx = (p / 100.0) * (n - 1);
    int lo = (int)idx;
    int hi = lo + 1 < n ? lo + 1 : lo;
    double frac = idx - lo;
    return sorted[lo] * (1.0 - frac) + sorted[hi] * frac;
}

int main(int argc, char **argv) {
    if (argc < 6) {
        fprintf(stderr, "usage: %s <host> <port> <path> <concurrency> <requests_per_worker> [keep_alive=1] [--trace-client]\n", argv[0]);
        return 2;
    }
    const char *host = argv[1];
    int port = atoi(argv[2]);
    const char *path = argv[3];
    int concurrency = atoi(argv[4]);
    int reqs = atoi(argv[5]);
    int keep_alive = argc >= 7 ? atoi(argv[6]) : 1;

    if (strcmp(host, "127.0.0.1") != 0 || port < 1 || port > 65535 ||
        concurrency < 1 || concurrency > 256 || reqs < 1 || reqs > 10000000 / concurrency)
        return 2;
    pthread_t *threads = calloc((size_t)concurrency, sizeof(pthread_t));
    WorkerArgs *args = calloc((size_t)concurrency, sizeof(WorkerArgs));
    if (!threads || !args) return 2;
    for (int i = 0; i < concurrency; i++) {
        args[i].host = host;
        args[i].port = port;
        args[i].path = path;
        args[i].requests = reqs;
        args[i].keep_alive = keep_alive;
        if (argc == 8 && strcmp(argv[7], "--trace-client") == 0) {
            args[i].trace = calloc((size_t)reqs, sizeof(ClientTime));
            if (!args[i].trace) return 2;
        }
        args[i].latencies_us = calloc((size_t)reqs, sizeof(double));
        if (!args[i].latencies_us) return 2;
    }

    uint64_t t0 = now_ns();
    for (int i = 0; i < concurrency; i++) {
        if (pthread_create(&threads[i], NULL, worker_main, &args[i]) != 0) return 2;
    }
    for (int i = 0; i < concurrency; i++) {
        pthread_join(threads[i], NULL);
    }
    uint64_t t1 = now_ns();

    int total_ok = 0, total_err = 0, total_reconn = 0;
    size_t body_bytes = 0;
    for (int i = 0; i < concurrency; i++) {
        total_ok += args[i].completed;
        total_err += args[i].errors;
        total_reconn += args[i].reconnects;
        if (args[i].body_bytes > 0) body_bytes = args[i].body_bytes;
    }

    double *all = calloc((size_t)(total_ok > 0 ? total_ok : 1), sizeof(double));
    if (!all) return 2;
    int pos = 0;
    double sum_us = 0.0;
    for (int i = 0; i < concurrency; i++) {
        for (int j = 0; j < args[i].completed; j++) {
            if (args[i].trace) {
                const ClientTime *t = &args[i].trace[j];
                printf("CLIENT %u %llu %llu %llu %lld\n", (unsigned)t->port,
                       (unsigned long long)t->start, (unsigned long long)t->end,
                       (unsigned long long)t->first, t->delay == UINT64_MAX ? -1LL : (long long)t->delay);
            }
            all[pos++] = args[i].latencies_us[j];
            sum_us += args[i].latencies_us[j];
        }
        free(args[i].trace);
        free(args[i].latencies_us);
    }
    qsort(all, (size_t)total_ok, sizeof(double), cmp_double);

    double elapsed_s = (double)(t1 - t0) / 1e9;
    double rps = elapsed_s > 0 ? (double)total_ok / elapsed_s : 0.0;
    double avg_us = total_ok > 0 ? sum_us / total_ok : 0.0;

    printf("HTTP_BENCH path=%s c=%d ka=%d ok=%d err=%d reconn=%d bytes=%zu elapsed_s=%.4f rps=%.1f avg_us=%.1f p50_us=%.1f p95_us=%.1f p99_us=%.1f min_us=%.1f max_us=%.1f\n",
           path, concurrency, keep_alive, total_ok, total_err, total_reconn, body_bytes,
           elapsed_s, rps, avg_us,
           percentile(all, total_ok, 50.0),
           percentile(all, total_ok, 95.0),
           percentile(all, total_ok, 99.0),
           total_ok > 0 ? all[0] : 0.0,
           total_ok > 0 ? all[total_ok - 1] : 0.0);

    free(all);
    free(args);
    free(threads);
    return total_err > 0 ? 1 : 0;
}
