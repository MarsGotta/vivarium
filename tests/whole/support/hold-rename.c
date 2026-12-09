// Plays "another program" at the moments a test written in Node cannot reach on its own: between the
// calls of Vivarium's save, after it has looked at a file and before the call that replaces it.
//
// Loaded into the debug app with DYLD_INSERT_LIBRARIES, it stands between the app and the calls that
// rename a file (rename, renameat, renamex_np and renameatx_np: the only ways to move a file over
// another atomically on macOS). Every call that has VIVARIUM_HOLD_NAME as the last part of its source or
// of its destination is held, in order, 1, 2, 3...: the library writes "held-<n>" in the folder
// VIVARIUM_HOLD_DIR, with the two paths of the call in it, and waits there, the call not yet made,
// until "go-<n>" or "go-all" exists in that folder (at most 20 seconds). Any other call goes through
// untouched.
//
// So a test sees the folder exactly as the save left it before its n-th call, can write the file as
// another program would, and can read what the file holds in the middle of the save. The library reads
// the arguments of the calls and changes nothing else.
#include <fcntl.h>
#include <stdatomic.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>

int renamex_np(const char *from, const char *to, unsigned int flags);
int renameatx_np(int fromfd, const char *from, int tofd, const char *to, unsigned int flags);

static atomic_int calls_held;

static int last_part_is(const char *path, const char *name) {
  if (path == NULL) return 0;
  const char *base = strrchr(path, '/');
  base = base != NULL ? base + 1 : path;
  return strcmp(base, name) == 0;
}

static int exists(const char *path) {
  struct stat info;
  return stat(path, &info) == 0;
}

static void hold(const char *from, const char *to) {
  const char *name = getenv("VIVARIUM_HOLD_NAME");
  const char *dir = getenv("VIVARIUM_HOLD_DIR");
  if (name == NULL || dir == NULL) return;
  if (!last_part_is(from, name) && !last_part_is(to, name)) return;
  int n = atomic_fetch_add(&calls_held, 1) + 1;
  char held[4096];
  char go[4096];
  char all[4096];
  snprintf(held, sizeof held, "%s/held-%d", dir, n);
  snprintf(go, sizeof go, "%s/go-%d", dir, n);
  snprintf(all, sizeof all, "%s/go-all", dir);
  int fd = open(held, O_WRONLY | O_CREAT | O_TRUNC, 0644);
  if (fd >= 0) {
    dprintf(fd, "%s -> %s\n", from != NULL ? from : "?", to != NULL ? to : "?");
    close(fd);
  }
  for (int waited = 0; waited < 20000 && !exists(go) && !exists(all); waited++) usleep(1000);
}

static int held_rename(const char *from, const char *to) {
  hold(from, to);
  return rename(from, to);
}

static int held_renameat(int fromfd, const char *from, int tofd, const char *to) {
  hold(from, to);
  return renameat(fromfd, from, tofd, to);
}

static int held_renamex_np(const char *from, const char *to, unsigned int flags) {
  hold(from, to);
  return renamex_np(from, to, flags);
}

static int held_renameatx_np(int fromfd, const char *from, int tofd, const char *to, unsigned int flags) {
  hold(from, to);
  return renameatx_np(fromfd, from, tofd, to, flags);
}

#define INTERPOSE(replacement, replacee)                                                         \
  __attribute__((used)) static struct {                                                          \
    const void *replacement_;                                                                    \
    const void *replacee_;                                                                       \
  } interpose_##replacee __attribute__((section("__DATA,__interpose"))) = {                      \
      (const void *)(unsigned long)&replacement, (const void *)(unsigned long)&replacee}

INTERPOSE(held_rename, rename);
INTERPOSE(held_renameat, renameat);
INTERPOSE(held_renamex_np, renamex_np);
INTERPOSE(held_renameatx_np, renameatx_np);
