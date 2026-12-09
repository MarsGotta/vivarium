// Plays "another program" at the one moment a test written in Node cannot reach on its own: after
// Vivarium has made its last look at a file and before the call that puts its new bytes in place.
//
// Loaded into the debug app with DYLD_INSERT_LIBRARIES, it stands between the app and the calls
// that rename a file over another (rename, renameat, renamex_np and renameatx_np: the only ways to
// replace a file atomically on macOS). The first call whose destination is called VIVARIUM_HOLD_NAME
// is held: the library creates "held" in the folder VIVARIUM_HOLD_DIR and waits there, with nothing
// done yet, until "go" exists in that folder (at most 20 seconds), and then lets the call through.
// Any call after that one, and any call that puts another name in place, goes through untouched.
//
// Whatever Vivarium looked at before this call, it cannot have looked at what a program writes while
// the call is held: that is what a save has to survive. The library reads the call's arguments and
// changes nothing else.
#include <fcntl.h>
#include <stdatomic.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>

int renamex_np(const char *from, const char *to, unsigned int flags);
int renameatx_np(int fromfd, const char *from, int tofd, const char *to, unsigned int flags);

static atomic_int held_once;

static void hold(const char *to) {
  const char *name = getenv("VIVARIUM_HOLD_NAME");
  const char *dir = getenv("VIVARIUM_HOLD_DIR");
  if (name == NULL || dir == NULL || to == NULL) return;
  const char *base = strrchr(to, '/');
  base = base != NULL ? base + 1 : to;
  if (strcmp(base, name) != 0) return;
  if (atomic_exchange(&held_once, 1)) return;
  char held[4096];
  char go[4096];
  snprintf(held, sizeof held, "%s/held", dir);
  snprintf(go, sizeof go, "%s/go", dir);
  int fd = open(held, O_WRONLY | O_CREAT | O_TRUNC, 0644);
  if (fd >= 0) close(fd);
  struct stat info;
  for (int waited = 0; waited < 20000 && stat(go, &info) != 0; waited++) usleep(1000);
}

static int held_rename(const char *from, const char *to) {
  hold(to);
  return rename(from, to);
}

static int held_renameat(int fromfd, const char *from, int tofd, const char *to) {
  hold(to);
  return renameat(fromfd, from, tofd, to);
}

static int held_renamex_np(const char *from, const char *to, unsigned int flags) {
  hold(to);
  return renamex_np(from, to, flags);
}

static int held_renameatx_np(int fromfd, const char *from, int tofd, const char *to, unsigned int flags) {
  hold(to);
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
