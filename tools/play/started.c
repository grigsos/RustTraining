/* Linked into each Rust example by tools/play.py. Notes the time just before main() starts,
   because macOS first scans every new program, and that wait is not the example's fault. */
#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <time.h>
#include <unistd.h>

__attribute__((constructor)) static void note_start(void) {
    const char *path = getenv("PLAY_STARTED");
    if (!path) return;
    int file = open(path, O_WRONLY | O_CREAT | O_EXCL, 0600);
    if (file < 0) return;
    struct timespec now;
    clock_gettime(CLOCK_MONOTONIC, &now);
    dprintf(file, "%lld.%09ld", (long long)now.tv_sec, now.tv_nsec);
    close(file);
}
