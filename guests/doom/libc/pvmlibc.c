/*
 * Minimal freestanding libc for running doomgeneric as a PVM2 guest.
 * No OS: files are an in-memory read-only filesystem (the embedded IWAD); writes are
 * discarded; console output goes to a ring buffer; malloc is a bump allocator over a
 * static heap; anything that should never run (floating point, abort) traps.
 */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <ctype.h>
#include <errno.h>
#include <stdint.h>
#include <unistd.h>
#include <sys/stat.h>
#include <sys/time.h>
#include <time.h>
#include <signal.h>

_Noreturn static void pvm_trap(void) {
#if defined(__riscv) && (__riscv_xlen == 32)
    for (;;) __asm__ volatile("ebreak");
#else
    for (;;) __asm__ volatile(".word 0x0000000b");
#endif
}
_Noreturn void __pvm_assert_fail(void) { pvm_trap(); }
_Noreturn void abort(void) { pvm_trap(); }
_Noreturn void exit(int code) { (void)code; pvm_trap(); }

int errno;

/* ---------------------------------------------------------------- memory */
#define HEAP_SIZE (12u << 20)
static unsigned char heap[HEAP_SIZE] __attribute__((aligned(16)));
static size_t heap_top;

void *malloc(size_t n) {
    size_t a = (heap_top + 15) & ~(size_t)15;
    if (a + n + 16 > HEAP_SIZE) return NULL;
    *(size_t *)(heap + a) = n;
    heap_top = a + 16 + n;
    return heap + a + 16;
}
void free(void *p) { (void)p; }
void *calloc(size_t n, size_t sz) {
    void *p = malloc(n * sz);
    if (p) memset(p, 0, n * sz);
    return p;
}
void *realloc(void *p, size_t n) {
    if (!p) return malloc(n);
    size_t old = *(size_t *)((unsigned char *)p - 16);
    void *q = malloc(n);
    if (q) memcpy(q, p, old < n ? old : n);
    return q;
}

/* Word-at-a-time memory routines: every guest instruction is proven, so byte loops are
 * ~8x more expensive than they need to be. no_builtin stops clang turning these loops
 * back into calls to themselves. */
#if defined(__riscv) && (__riscv_xlen == 32)
typedef uint32_t pvm_word;
#define PVM_WORD_ALIGN 3u
#define PVM_WORD_BYTES 4u
__attribute__((no_builtin)) void *memcpy(void *d, const void *s, size_t n) {
    unsigned char *dd = d;
    const unsigned char *ss = s;
    if ((((unsigned long)dd ^ (unsigned long)ss) & PVM_WORD_ALIGN) == 0) {
        while (n && ((unsigned long)dd & PVM_WORD_ALIGN)) { *dd++ = *ss++; n--; }
        pvm_word *dw = (pvm_word *)dd;
        const pvm_word *sw = (const pvm_word *)ss;
        for (; n >= 16; n -= 16, dw += 4, sw += 4) {
            pvm_word a = sw[0], b = sw[1], c = sw[2], e = sw[3];
            dw[0] = a; dw[1] = b; dw[2] = c; dw[3] = e;
        }
        for (; n >= PVM_WORD_BYTES; n -= PVM_WORD_BYTES) *dw++ = *sw++;
        dd = (unsigned char *)dw;
        ss = (const unsigned char *)sw;
    }
    while (n--) *dd++ = *ss++;
    return d;
}
__attribute__((no_builtin)) void *memmove(void *d, const void *s, size_t n) {
    unsigned char *dd = d;
    const unsigned char *ss = s;
    if (dd == ss || n == 0) return d;
    if (dd < ss || dd >= ss + n) return memcpy(d, s, n);
    if ((((unsigned long)dd ^ (unsigned long)ss) & PVM_WORD_ALIGN) == 0) {
        while (n && ((unsigned long)(dd + n) & PVM_WORD_ALIGN)) { n--; dd[n] = ss[n]; }
        while (n >= PVM_WORD_BYTES) { n -= PVM_WORD_BYTES; *(pvm_word *)(dd + n) = *(const pvm_word *)(ss + n); }
    }
    while (n) { n--; dd[n] = ss[n]; }
    return d;
}
__attribute__((no_builtin)) void *memset(void *d, int c, size_t n) {
    unsigned char *dd = d;
    while (n && ((unsigned long)dd & PVM_WORD_ALIGN)) { *dd++ = (unsigned char)c; n--; }
    pvm_word v = (unsigned char)c;
    v |= v << 8; v |= v << 16;
    pvm_word *dw = (pvm_word *)dd;
    for (; n >= 16; n -= 16, dw += 4) { dw[0] = v; dw[1] = v; dw[2] = v; dw[3] = v; }
    for (; n >= PVM_WORD_BYTES; n -= PVM_WORD_BYTES) *dw++ = v;
    dd = (unsigned char *)dw;
    while (n--) *dd++ = (unsigned char)c;
    return d;
}
#else
typedef unsigned long long pvm_w64;
__attribute__((no_builtin)) void *memcpy(void *d, const void *s, size_t n) {
    unsigned char *dd = d;
    const unsigned char *ss = s;
    if ((((unsigned long)dd ^ (unsigned long)ss) & 7) == 0) {
        while (n && ((unsigned long)dd & 7)) { *dd++ = *ss++; n--; }
        pvm_w64 *dw = (pvm_w64 *)dd;
        const pvm_w64 *sw = (const pvm_w64 *)ss;
        for (; n >= 32; n -= 32, dw += 4, sw += 4) {
            pvm_w64 a = sw[0], b = sw[1], c = sw[2], e = sw[3];
            dw[0] = a; dw[1] = b; dw[2] = c; dw[3] = e;
        }
        for (; n >= 8; n -= 8) *dw++ = *sw++;
        dd = (unsigned char *)dw;
        ss = (const unsigned char *)sw;
    }
    while (n--) *dd++ = *ss++;
    return d;
}
__attribute__((no_builtin)) void *memmove(void *d, const void *s, size_t n) {
    unsigned char *dd = d;
    const unsigned char *ss = s;
    if (dd == ss || n == 0) return d;
    if (dd < ss || dd >= ss + n) return memcpy(d, s, n);
    /* overlapping, copy backwards */
    if ((((unsigned long)dd ^ (unsigned long)ss) & 7) == 0) {
        while (n && ((unsigned long)(dd + n) & 7)) { n--; dd[n] = ss[n]; }
        while (n >= 8) { n -= 8; *(pvm_w64 *)(dd + n) = *(const pvm_w64 *)(ss + n); }
    }
    while (n) { n--; dd[n] = ss[n]; }
    return d;
}
__attribute__((no_builtin)) void *memset(void *d, int c, size_t n) {
    unsigned char *dd = d;
    while (n && ((unsigned long)dd & 7)) { *dd++ = (unsigned char)c; n--; }
    pvm_w64 v = (unsigned char)c;
    v |= v << 8; v |= v << 16; v |= v << 32;
    pvm_w64 *dw = (pvm_w64 *)dd;
    for (; n >= 32; n -= 32, dw += 4) { dw[0] = v; dw[1] = v; dw[2] = v; dw[3] = v; }
    for (; n >= 8; n -= 8) *dw++ = v;
    dd = (unsigned char *)dw;
    while (n--) *dd++ = (unsigned char)c;
    return d;
}
#endif
int memcmp(const void *a, const void *b, size_t n) {
    const unsigned char *x = a, *y = b;
    for (; n; n--, x++, y++)
        if (*x != *y) return *x - *y;
    return 0;
}
void *memchr(const void *s, int c, size_t n) {
    const unsigned char *p = s;
    for (; n; n--, p++)
        if (*p == (unsigned char)c) return (void *)p;
    return NULL;
}

/* ---------------------------------------------------------------- strings */
size_t strlen(const char *s) { size_t n = 0; while (s[n]) n++; return n; }
char *strcpy(char *d, const char *s) { char *r = d; while ((*d++ = *s++)); return r; }
char *strncpy(char *d, const char *s, size_t n) {
    size_t i = 0;
    for (; i < n && s[i]; i++) d[i] = s[i];
    for (; i < n; i++) d[i] = 0;
    return d;
}
char *strcat(char *d, const char *s) { strcpy(d + strlen(d), s); return d; }
char *strncat(char *d, const char *s, size_t n) {
    char *e = d + strlen(d);
    while (n-- && *s) *e++ = *s++;
    *e = 0;
    return d;
}
int strcmp(const char *a, const char *b) {
    while (*a && *a == *b) a++, b++;
    return (unsigned char)*a - (unsigned char)*b;
}
int strncmp(const char *a, const char *b, size_t n) {
    for (; n; n--, a++, b++) {
        if (*a != *b || !*a) return (unsigned char)*a - (unsigned char)*b;
    }
    return 0;
}
int strcasecmp(const char *a, const char *b) {
    while (*a && tolower(*a) == tolower(*b)) a++, b++;
    return tolower((unsigned char)*a) - tolower((unsigned char)*b);
}
int strncasecmp(const char *a, const char *b, size_t n) {
    for (; n; n--, a++, b++) {
        int x = tolower((unsigned char)*a), y = tolower((unsigned char)*b);
        if (x != y || !x) return x - y;
    }
    return 0;
}
char *strchr(const char *s, int c) {
    for (;; s++) {
        if (*s == (char)c) return (char *)s;
        if (!*s) return NULL;
    }
}
char *strrchr(const char *s, int c) {
    const char *r = NULL;
    for (;; s++) {
        if (*s == (char)c) r = s;
        if (!*s) return (char *)r;
    }
}
char *strstr(const char *h, const char *n) {
    size_t l = strlen(n);
    for (; *h; h++)
        if (!strncmp(h, n, l)) return (char *)h;
    return l ? NULL : (char *)h;
}
char *strdup(const char *s) {
    char *d = malloc(strlen(s) + 1);
    if (d) strcpy(d, s);
    return d;
}
char *strerror(int e) { (void)e; return "error"; }

long strtol(const char *s, char **end, int base) {
    while (isspace(*s)) s++;
    int neg = 0;
    if (*s == '-' || *s == '+') neg = *s++ == '-';
    if ((base == 0 || base == 16) && s[0] == '0' && (s[1] == 'x' || s[1] == 'X')) {
        s += 2;
        base = 16;
    } else if (base == 0 && s[0] == '0') {
        base = 8;
    } else if (base == 0) {
        base = 10;
    }
    long v = 0;
    for (;; s++) {
        int d;
        if (isdigit(*s)) d = *s - '0';
        else if (isalpha(*s)) d = tolower(*s) - 'a' + 10;
        else break;
        if (d >= base) break;
        v = v * base + d;
    }
    if (end) *end = (char *)s;
    return neg ? -v : v;
}
unsigned long strtoul(const char *s, char **end, int base) { return (unsigned long)strtol(s, end, base); }
int atoi(const char *s) { return (int)strtol(s, NULL, 10); }
long atol(const char *s) { return strtol(s, NULL, 10); }
int abs(int x) { return x < 0 ? -x : x; }
long labs(long x) { return x < 0 ? -x : x; }
char *getenv(const char *n) { (void)n; return NULL; }
int system(const char *c) { (void)c; return -1; }

void qsort(void *base, size_t n, size_t sz, int (*cmp)(const void *, const void *)) {
    unsigned char *b = base, tmp[256];
    if (sz > sizeof tmp) pvm_trap();
    for (size_t i = 1; i < n; i++) {
        for (size_t j = i; j > 0 && cmp(b + (j - 1) * sz, b + j * sz) > 0; j--) {
            memcpy(tmp, b + j * sz, sz);
            memcpy(b + j * sz, b + (j - 1) * sz, sz);
            memcpy(b + (j - 1) * sz, tmp, sz);
        }
    }
}

/* ---------------------------------------------------------------- floating point
 * DOOM's game and renderer are fixed-point; float only appears in config parsing and
 * mouse acceleration, which never run here. Trap instead of computing silently wrong. */
#define TRAPF(name) double name() { pvm_trap(); }
TRAPF(fabs) TRAPF(atan) TRAPF(tan) TRAPF(sin) TRAPF(cos) TRAPF(sqrt) TRAPF(floor) TRAPF(pow)
double atof(const char *s) { (void)s; pvm_trap(); }

/* ---------------------------------------------------------------- formatted output */
typedef struct { char *buf; size_t cap, len; } sink_t;
static void sput(sink_t *s, char c) {
    if (s->len + 1 < s->cap) s->buf[s->len] = c;
    s->len++;
}
static void sputs(sink_t *s, const char *str, int width, int left, int prec) {
    int n = 0;
    while (str[n] && (prec < 0 || n < prec)) n++;
    if (!left) for (int i = n; i < width; i++) sput(s, ' ');
    for (int i = 0; i < n; i++) sput(s, str[i]);
    if (left) for (int i = n; i < width; i++) sput(s, ' ');
}
static void sputu(sink_t *s, unsigned long long v, int base, int upper, int neg, int width, int zero, int left, int prec) {
    char tmp[64];
    int n = 0;
    const char *dg = upper ? "0123456789ABCDEF" : "0123456789abcdef";
    do { tmp[n++] = dg[v % base]; v /= base; } while (v);
    while (n < prec && n < 63) tmp[n++] = '0'; /* precision = minimum digits */
    int len = n + neg;
    if (!left && !zero) for (int i = len; i < width; i++) sput(s, ' ');
    if (neg) sput(s, '-');
    if (!left && zero) for (int i = len; i < width; i++) sput(s, '0');
    while (n) sput(s, tmp[--n]);
    if (left) for (int i = len; i < width; i++) sput(s, ' ');
}

int vsnprintf(char *out, size_t cap, const char *f, va_list ap) {
    sink_t s = { out, cap, 0 };
    for (; *f; f++) {
        if (*f != '%') { sput(&s, *f); continue; }
        f++;
        int left = 0, zero = 0, width = 0, prec = -1, lng = 0;
        for (;; f++) {
            if (*f == '-') left = 1;
            else if (*f == '0') zero = 1;
            else if (*f == '+' || *f == ' ' || *f == '#') {}
            else break;
        }
        if (*f == '*') { width = va_arg(ap, int); f++; }
        while (isdigit(*f)) width = width * 10 + (*f++ - '0');
        if (*f == '.') {
            f++;
            prec = 0;
            if (*f == '*') { prec = va_arg(ap, int); f++; }
            while (isdigit(*f)) prec = prec * 10 + (*f++ - '0');
        }
        while (*f == 'l' || *f == 'h' || *f == 'z') { if (*f == 'l' || *f == 'z') lng++; f++; }
        switch (*f) {
        case 'd': case 'i': {
            long long v = lng ? va_arg(ap, long long) : va_arg(ap, int);
            sputu(&s, v < 0 ? -(unsigned long long)v : (unsigned long long)v, 10, 0, v < 0, width, zero, left, prec);
            break;
        }
        case 'u': case 'x': case 'X': case 'o': {
            unsigned long long v = lng ? va_arg(ap, unsigned long long) : va_arg(ap, unsigned);
            int base = *f == 'u' ? 10 : *f == 'o' ? 8 : 16;
            sputu(&s, v, base, *f == 'X', 0, width, zero, left, prec);
            break;
        }
        case 'p':
            sputs(&s, "0x", 0, 0, -1);
            sputu(&s, (unsigned long long)va_arg(ap, void *), 16, 0, 0, width, zero, left, -1);
            break;
        case 's': {
            const char *str = va_arg(ap, const char *);
            sputs(&s, str ? str : "(null)", width, left, prec);
            break;
        }
        case 'c': sput(&s, (char)va_arg(ap, int)); break;
        case 'f': case 'g': case 'e': (void)va_arg(ap, double); sputs(&s, "?", width, left, -1); break;
        case '%': sput(&s, '%'); break;
        default: sput(&s, '%'); if (*f) sput(&s, *f); else f--; break;
        }
    }
    if (cap) out[s.len < cap ? s.len : cap - 1] = 0;
    return (int)s.len;
}
int snprintf(char *s, size_t n, const char *f, ...) {
    va_list ap; va_start(ap, f); int r = vsnprintf(s, n, f, ap); va_end(ap); return r;
}
int sprintf(char *s, const char *f, ...) {
    va_list ap; va_start(ap, f); int r = vsnprintf(s, (size_t)-1 >> 1, f, ap); va_end(ap); return r;
}

/* console: a ring buffer the host can read out of memory */
char pvm_console[4096];
unsigned pvm_console_len;
static void con_write(const char *p, size_t n) {
    for (size_t i = 0; i < n; i++) pvm_console[(pvm_console_len++) % sizeof pvm_console] = p[i];
}

/* ---------------------------------------------------------------- files */
struct pvm_file { const unsigned char *data; size_t size, pos; int kind; };
enum { F_MEM = 1, F_SINK = 2, F_CON = 3 };
static struct pvm_file f_stdin = { 0, 0, 0, F_SINK }, f_stdout = { 0, 0, 0, F_CON }, f_stderr = { 0, 0, 0, F_CON };
FILE *stdin = &f_stdin, *stdout = &f_stdout, *stderr = &f_stderr;

#ifdef RV32I_EXTERNAL_IWAD
extern const unsigned char *rv32i_iwad_ptr;
extern size_t rv32i_iwad_len;
#else
extern const unsigned char pvm_iwad[];
extern const unsigned char pvm_iwad_end[];
#endif
static struct pvm_file files[8];

FILE *fopen(const char *path, const char *mode) {
    const char *base = strrchr(path, '/');
    base = base ? base + 1 : path;
    if (mode[0] == 'r' && !strcasecmp(base, "doom1.wad")) {
        for (int i = 0; i < 8; i++) {
            if (!files[i].kind) {
#ifdef RV32I_EXTERNAL_IWAD
                files[i] = (struct pvm_file){ rv32i_iwad_ptr, rv32i_iwad_len, 0, F_MEM };
#else
                files[i] = (struct pvm_file){ pvm_iwad, (size_t)(pvm_iwad_end - pvm_iwad), 0, F_MEM };
#endif
                return &files[i];
            }
        }
        return NULL;
    }
    if (mode[0] == 'w' || mode[0] == 'a') {
        for (int i = 0; i < 8; i++) {
            if (!files[i].kind) {
                files[i] = (struct pvm_file){ 0, 0, 0, F_SINK };
                return &files[i];
            }
        }
    }
    errno = ENOENT;
    return NULL;
}
int fclose(FILE *f) { if (f && f != stdout && f != stderr && f != stdin) f->kind = 0; return 0; }
size_t fread(void *p, size_t sz, size_t n, FILE *f) {
    if (!f || f->kind != F_MEM || !sz) return 0;
    size_t want = sz * n, left = f->size - f->pos;
    if (want > left) want = left - left % sz;
    memcpy(p, f->data + f->pos, want);
    f->pos += want;
    return want / sz;
}
size_t fwrite(const void *p, size_t sz, size_t n, FILE *f) {
    if (f && f->kind == F_CON) con_write(p, sz * n);
    return n;
}
int fseek(FILE *f, long off, int whence) {
    if (!f || f->kind != F_MEM) return -1;
    long b = whence == SEEK_SET ? 0 : whence == SEEK_CUR ? (long)f->pos : (long)f->size;
    if (b + off < 0 || (size_t)(b + off) > f->size) return -1;
    f->pos = (size_t)(b + off);
    return 0;
}
long ftell(FILE *f) { return f ? (long)f->pos : -1; }
int fflush(FILE *f) { (void)f; return 0; }
int feof(FILE *f) { return f && f->kind == F_MEM && f->pos >= f->size; }
int fgetc(FILE *f) {
    unsigned char c;
    return fread(&c, 1, 1, f) == 1 ? c : EOF;
}
char *fgets(char *s, int n, FILE *f) {
    int i = 0;
    while (i + 1 < n) {
        int c = fgetc(f);
        if (c == EOF) break;
        s[i++] = (char)c;
        if (c == '\n') break;
    }
    if (!i) return NULL;
    s[i] = 0;
    return s;
}
int fputs(const char *s, FILE *f) { fwrite(s, 1, strlen(s), f); return 0; }
int fputc(int c, FILE *f) { char ch = (char)c; fwrite(&ch, 1, 1, f); return c; }
int putchar(int c) { return fputc(c, stdout); }
int puts(const char *s) { fputs(s, stdout); fputc('\n', stdout); return 0; }
int vfprintf(FILE *f, const char *fmt, va_list ap) {
    char buf[512];
    int n = vsnprintf(buf, sizeof buf, fmt, ap);
    fwrite(buf, 1, (size_t)(n < (int)sizeof buf ? n : (int)sizeof buf - 1), f);
    return n;
}
int vprintf(const char *fmt, va_list ap) { return vfprintf(stdout, fmt, ap); }
int fprintf(FILE *f, const char *fmt, ...) {
    va_list ap; va_start(ap, fmt); int r = vfprintf(f, fmt, ap); va_end(ap); return r;
}
int printf(const char *fmt, ...) {
    va_list ap; va_start(ap, fmt); int r = vfprintf(stdout, fmt, ap); va_end(ap); return r;
}
int remove(const char *p) { (void)p; return -1; }
int rename(const char *a, const char *b) { (void)a; (void)b; return -1; }

/* minimal sscanf: whitespace, literals, %d %i %u %x %s */
int sscanf(const char *s, const char *f, ...) {
    va_list ap;
    va_start(ap, f);
    int n = 0;
    for (; *f; f++) {
        if (isspace(*f)) { while (isspace(*s)) s++; continue; }
        if (*f != '%') { if (*s != *f) break; s++; continue; }
        f++;
        while (*f == 'l' || *f == 'h') f++;
        while (isspace(*s)) s++;
        char *end;
        if (*f == 'd' || *f == 'i' || *f == 'u' || *f == 'x') {
            long v = strtol(s, &end, *f == 'x' ? 16 : *f == 'i' ? 0 : 10);
            if (end == s) break;
            *va_arg(ap, int *) = (int)v;
            s = end;
            n++;
        } else if (*f == 's') {
            char *d = va_arg(ap, char *);
            if (!*s) break;
            while (*s && !isspace(*s)) *d++ = *s++;
            *d = 0;
            n++;
        } else {
            break;
        }
    }
    va_end(ap);
    return n;
}

/* ---------------------------------------------------------------- posix-ish */
int open(const char *p, int fl, ...) { (void)p; (void)fl; errno = ENOENT; return -1; }
int close(int fd) { (void)fd; return 0; }
ssize_t read(int fd, void *p, size_t n) { (void)fd; (void)p; (void)n; return -1; }
ssize_t write(int fd, const void *p, size_t n) { if (fd == 1 || fd == 2) con_write(p, n); return (ssize_t)n; }
off_t lseek(int fd, off_t o, int w) { (void)fd; (void)o; (void)w; return -1; }
int access(const char *p, int m) {
    (void)m;
    FILE *f = fopen(p, "r");
    if (!f) return -1;
    fclose(f);
    return 0;
}
int unlink(const char *p) { (void)p; return -1; }
int usleep(unsigned us) { (void)us; return 0; }
int isatty(int fd) { (void)fd; return 0; }
int stat(const char *p, struct stat *st) {
    FILE *f = fopen(p, "r");
    if (!f) return -1;
    st->st_size = (long)f->size;
    st->st_mode = 0;
    fclose(f);
    return 0;
}
int mkdir(const char *p, int m) { (void)p; (void)m; return 0; }
time_t time(time_t *t) { if (t) *t = 0; return 0; }
sighandler_t signal(int s, sighandler_t h) { (void)s; (void)h; return SIG_DFL; }

/* soft-float builtins: only referenced by timedemo stats and the mouse-speed box */
#define TRAPV(name) void name(void) { pvm_trap(); }
TRAPV(__floatsisf) TRAPV(__mulsf3) TRAPV(__divsf3) TRAPV(__extendsfdf2) TRAPV(__addsf3)
TRAPV(__subsf3) TRAPV(__ltdf2) TRAPV(__gtdf2) TRAPV(__fixsfsi) TRAPV(__fixdfsi) TRAPV(__floatsidf)
TRAPV(__muldf3) TRAPV(__divdf3) TRAPV(__adddf3) TRAPV(__subdf3) TRAPV(__truncdfsf2)
