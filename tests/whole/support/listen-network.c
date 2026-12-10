#include <fcntl.h>
#include <netinet/in.h>
#include <spawn.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/socket.h>
#include <sys/uio.h>
#include <unistd.h>

static void record(const char *event) {
    const char *path = getenv("VIVARIUM_TEST_SOCKET_LOG");
    if (!path) return;
    int log = open(path, O_WRONLY | O_APPEND | O_CREAT, 0600);
    if (log >= 0) {
        (void)write(log, event, strlen(event));
        close(log);
    }
}

static int is_ip(int domain) {
    return domain == AF_INET || domain == AF_INET6;
}

static int watched_socket(int domain, int type, int protocol) {
    record(is_ip(domain) ? "IP socket\n" : "native socket\n");
    return socket(domain, type, protocol);
}

static int watched_socketpair(int domain, int type, int protocol, int pair[2]) {
    record("socket pair\n");
    return socketpair(domain, type, protocol, pair);
}

static int watched_connect(int fd, const struct sockaddr *address, socklen_t size) {
    if (address && is_ip(address->sa_family)) record("IP connect\n");
    return connect(fd, address, size);
}

static int is_driver_connection(int fd, int family) {
    struct sockaddr_storage local;
    socklen_t size = sizeof(local);
    const char *port = getenv("TAURI_WEBDRIVER_PORT");
    if (!port || getsockname(fd, (struct sockaddr *)&local, &size) != 0) return 0;
    in_port_t local_port = family == AF_INET
        ? ((struct sockaddr_in *)&local)->sin_port
        : ((struct sockaddr_in6 *)&local)->sin6_port;
    return ntohs(local_port) == strtoul(port, NULL, 10);
}

static void record_send(int fd, const struct sockaddr *address) {
    if (address) {
        if (is_ip(address->sa_family)) record("IP send\n");
        return;
    }
    struct sockaddr_storage peer;
    socklen_t size = sizeof(peer);
    if (getpeername(fd, (struct sockaddr *)&peer, &size) == 0 &&
        is_ip(peer.ss_family) && !is_driver_connection(fd, peer.ss_family)) {
        record("IP send\n");
    }
}

static ssize_t watched_write(int fd, const void *bytes, size_t size) {
    record_send(fd, NULL);
    return write(fd, bytes, size);
}

static ssize_t watched_writev(int fd, const struct iovec *iov, int count) {
    record_send(fd, NULL);
    return writev(fd, iov, count);
}

static ssize_t watched_send(int fd, const void *bytes, size_t size, int flags) {
    record_send(fd, NULL);
    return send(fd, bytes, size, flags);
}

static ssize_t watched_sendmsg(int fd, const struct msghdr *message, int flags) {
    record_send(fd, message ? message->msg_name : NULL);
    return sendmsg(fd, message, flags);
}

static ssize_t watched_sendto(int fd, const void *bytes, size_t size, int flags,
                              const struct sockaddr *address, socklen_t length) {
    record_send(fd, address);
    return sendto(fd, bytes, size, flags, address, length);
}

static void record_spawn(const char *path) {
    char event[4096];
    int size = snprintf(event, sizeof(event), "helper process: %s\n", path);
    record(size >= 0 && (size_t)size < sizeof(event) ? event : "helper process\n");
}

static int watched_posix_spawn(pid_t *pid, const char *path, const posix_spawn_file_actions_t *actions,
                               const posix_spawnattr_t *attrs, char *const argv[], char *const envp[]) {
    record_spawn(path);
    return posix_spawn(pid, path, actions, attrs, argv, envp);
}

static int watched_posix_spawnp(pid_t *pid, const char *path, const posix_spawn_file_actions_t *actions,
                                const posix_spawnattr_t *attrs, char *const argv[], char *const envp[]) {
    record_spawn(path);
    return posix_spawnp(pid, path, actions, attrs, argv, envp);
}

static pid_t watched_fork(void) {
    record("helper process\n");
    return fork();
}

#define INTERPOSE(function) { (const void *)watched_##function, (const void *)function }

__attribute__((used, section("__DATA,__interpose")))
static const struct { const void *replacement; const void *original; } interpose[] = {
    INTERPOSE(socket), INTERPOSE(socketpair), INTERPOSE(connect), INTERPOSE(write), INTERPOSE(writev),
    INTERPOSE(send), INTERPOSE(sendmsg), INTERPOSE(sendto),
    INTERPOSE(posix_spawn), INTERPOSE(posix_spawnp), INTERPOSE(fork)
};
