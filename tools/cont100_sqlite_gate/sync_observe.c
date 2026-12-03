#define _GNU_SOURCE
#include <dlfcn.h>
#include <errno.h>
#include <inttypes.h>
#include <stdatomic.h>
#include <stdint.h>
#include <stdio.h>
#include <time.h>
#include <unistd.h>

/* Diagnostic only: report exact libc sync counts/times in the benchmarked
   target process, not its launcher. Raw return and errno are untouched.
   Syscalls bypassing libc are deliberately outside this control. */
struct totals {
    _Atomic uint64_t calls, ok, nanoseconds;
};
static struct totals counters[2];
static int (*next_sync[2])(int);
static uint64_t ns(struct timespec t) {
    return (uint64_t)t.tv_sec*UINT64_C(1000000000)+(uint64_t)t.tv_nsec;
}
__attribute__((constructor))
static void init(void) {
    next_sync[0] = dlsym(RTLD_NEXT, "fsync");
    next_sync[1] = dlsym(RTLD_NEXT, "fdatasync");
}
static int record(int kind, int fd) {
    if (!next_sync[kind]) { errno=ENOSYS; return -1; }
    struct timespec a={0},b={0};
    int incoming=errno;
    clock_gettime(CLOCK_MONOTONIC,&a);
    errno=incoming;
    int result=next_sync[kind](fd);
    int status=errno;
    clock_gettime(CLOCK_MONOTONIC,&b);
    atomic_fetch_add_explicit(&counters[kind].calls,1,memory_order_relaxed);
    atomic_fetch_add_explicit(&counters[kind].ok,result==0,memory_order_relaxed);
    atomic_fetch_add_explicit(&counters[kind].nanoseconds,ns(b)-ns(a),memory_order_relaxed);
    errno=status;
    return result;
}
int fsync(int fd) { return record(0,fd); }
int fdatasync(int fd) { return record(1,fd); }
__attribute__((destructor))
static void finish(void) {
    const char *names[]={"fsync","fdatasync"};
    for (int i=0;i<2;++i)
        fprintf(stderr,"SYNC_OBS,%s,%"PRIu64",%"PRIu64",%"PRIu64"\n",names[i],
            atomic_load_explicit(&counters[i].calls,memory_order_relaxed),
            atomic_load_explicit(&counters[i].ok,memory_order_relaxed),
            atomic_load_explicit(&counters[i].nanoseconds,memory_order_relaxed));
}
