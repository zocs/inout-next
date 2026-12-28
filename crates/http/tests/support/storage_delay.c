/* Linux test utility: hold real writes/fsync on explicitly owned staging files.
 * Build and load only through scripts/test_storage_runtime.py. No product hooks.
 */
#define _GNU_SOURCE
#include <dlfcn.h>
#include <errno.h>
#include <fcntl.h>
#include <limits.h>
#include <stdatomic.h>
#include <stdbool.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <sys/syscall.h>
#include <time.h>
#include <unistd.h>

static ssize_t (*next_write)(int, const void *, size_t);
static int (*next_fsync)(int);
static atomic_uint sequence;
static _Thread_local bool inside;

__attribute__((constructor)) static void initialize(void) {
    next_write = dlsym(RTLD_NEXT, "write");
    next_fsync = dlsym(RTLD_NEXT, "fsync");
}

static ssize_t real_write(int fd, const void *bytes, size_t count) {
    return next_write ? next_write(fd, bytes, count) : syscall(SYS_write, fd, bytes, count);
}

static void receipt(const char *root, const char *kind, unsigned slot,
                    const char *operation, int fd, const char *target, long result) {
    char path[PATH_MAX], text[PATH_MAX + 256];
    int length = snprintf(path, sizeof(path), "%s/%s-%u", root, kind, slot);
    if (length < 0 || (size_t)length >= sizeof(path)) return;
    length = snprintf(text, sizeof(text),
                      "operation=%s\npid=%ld\ntid=%ld\nfd=%d\ntarget=%s\nresult=%ld\n",
                      operation, (long)getpid(), syscall(SYS_gettid), fd, target, result);
    if (length < 0 || (size_t)length >= sizeof(text)) return;
    int output = open(path, O_WRONLY | O_CREAT | O_EXCL | O_CLOEXEC, 0600);
    if (output < 0) return;
    (void)real_write(output, text, (size_t)length);
    (void)close(output);
}

static unsigned hold(int fd, const char *operation, char *target) {
    const char *root = getenv("INOUT_TEST_STORAGE_GATE");
    const char *mode = getenv("INOUT_TEST_STORAGE_MODE");
    if (inside || !root || root[0] != '/' || !mode || strcmp(mode, operation)) return 0;
    char descriptor[64], prefix[PATH_MAX], release[PATH_MAX];
    struct stat metadata;
    if (fstat(fd, &metadata) || !S_ISREG(metadata.st_mode)) return 0;
    int length = snprintf(descriptor, sizeof(descriptor), "/proc/self/fd/%d", fd);
    if (length < 0 || (size_t)length >= sizeof(descriptor)) return 0;
    ssize_t bytes = readlink(descriptor, target, PATH_MAX - 1);
    if (bytes < 0) return 0;
    target[bytes] = '\0';
    length = snprintf(prefix, sizeof(prefix), "%s/share/", root);
    if (length < 0 || (size_t)length >= sizeof(prefix)) return 0;
    if (strncmp(target, prefix, (size_t)length) || !strstr(target, "/INOUTTMP/")) return 0;
    const char *limit_text = getenv("INOUT_TEST_STORAGE_LIMIT");
    unsigned limit = limit_text ? (unsigned)strtoul(limit_text, NULL, 10) : 2;
    unsigned slot = atomic_fetch_add(&sequence, 1) + 1;
    if (slot > limit || slot > 2) return 0;
    length = snprintf(release, sizeof(release), "%s/release", root);
    if (length < 0 || (size_t)length >= sizeof(release)) return 0;
    inside = true;
    receipt(root, "entered", slot, operation, fd, target, -1);
    struct timespec start, now, interval = {.tv_sec = 0, .tv_nsec = 5000000};
    (void)clock_gettime(CLOCK_MONOTONIC, &start);
    while (access(release, F_OK)) {
        (void)nanosleep(&interval, NULL);
        (void)clock_gettime(CLOCK_MONOTONIC, &now);
        /* A dead test controller cannot strand a worker in this test gate. */
        if (now.tv_sec - start.tv_sec >= 10) break;
    }
    inside = false;
    return slot;
}

ssize_t write(int fd, const void *bytes, size_t count) {
    int saved_errno = errno;
    char target[PATH_MAX];
    unsigned slot = hold(fd, "write", target);
    errno = saved_errno;
    ssize_t result = real_write(fd, bytes, count);
    saved_errno = errno;
    if (slot) receipt(getenv("INOUT_TEST_STORAGE_GATE"), "finished", slot,
                      "write", fd, target, (long)result);
    errno = saved_errno;
    return result;
}

int fsync(int fd) {
    int saved_errno = errno;
    char target[PATH_MAX];
    unsigned slot = hold(fd, "fsync", target);
    errno = saved_errno;
    int result = next_fsync ? next_fsync(fd) : (int)syscall(SYS_fsync, fd);
    saved_errno = errno;
    if (slot) receipt(getenv("INOUT_TEST_STORAGE_GATE"), "finished", slot,
                      "fsync", fd, target, result);
    errno = saved_errno;
    return result;
}
