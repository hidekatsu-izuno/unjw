// Linux x86-64 CPU samples from the benchmark's own server. Keep the signal
// handler allocation-free. Resolve executable-relative PCs after shutdown.
#define _GNU_SOURCE
#include <fcntl.h>
#include <signal.h>
#include <stdint.h>
#include <stdlib.h>
#include <sys/time.h>
#include <sys/syscall.h>
#include <ucontext.h>
#include <unistd.h>
#include <errno.h>

static int output;

static void sample(int sig, siginfo_t *info, void *ctx) {
    int saved = errno;
    uint64_t record[2] = {
        ((ucontext_t *)ctx)->uc_mcontext.gregs[REG_RIP],
        syscall(SYS_gettid)
    };
    ssize_t n = write(output, record, sizeof record);
    (void)n;
    errno = saved;
}

__attribute__((constructor)) static void start(void) {
    char *path = getenv("UNJW_SAMPLE_FILE");
    if (!path) return;
    output = open(path, O_WRONLY | O_CREAT | O_EXCL | O_APPEND | O_CLOEXEC, 0600);
    if (output < 0) return;
    struct sigaction action = { .sa_sigaction = sample, .sa_flags = SA_SIGINFO | SA_RESTART | SA_ONSTACK };
    sigemptyset(&action.sa_mask);
    if (sigaction(SIGPROF, &action, NULL)) return;
    struct itimerval interval = { {0, 1000}, {0, 1000} };
    setitimer(ITIMER_PROF, &interval, NULL);
}
