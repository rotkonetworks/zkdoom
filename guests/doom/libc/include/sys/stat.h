#pragma once
struct stat { long st_size; int st_mode; };
int stat(const char *path, struct stat *st);
int mkdir(const char *path, int mode);
#define S_ISDIR(m) 0
