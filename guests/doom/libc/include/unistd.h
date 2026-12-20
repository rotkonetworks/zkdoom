#pragma once
#include <stddef.h>
typedef long ssize_t;
typedef long off_t;
int close(int fd);
ssize_t read(int fd, void *p, size_t n);
ssize_t write(int fd, const void *p, size_t n);
off_t lseek(int fd, off_t off, int whence);
int access(const char *path, int mode);
int unlink(const char *path);
int usleep(unsigned us);
int isatty(int fd);
#define R_OK 4
#define W_OK 2
#define F_OK 0
