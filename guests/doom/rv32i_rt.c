/*
 * Minimal freestanding RV32I software arithmetic runtime (no libgcc/compiler-rt).
 * Compiled with -fno-builtin so clang does not recurse into itself.
 */
#include <stdint.h>

uint32_t __mulsi3(uint32_t a, uint32_t b) {
    uint32_t r = 0;
    while (b) {
        if (b & 1u) r += a;
        a <<= 1;
        b >>= 1;
    }
    return r;
}

uint64_t __udivmoddi4(uint64_t n, uint64_t d, uint64_t *rem) {
    uint64_t q = 0;
    uint64_t r = 0;
    if (d == 0) {
        if (rem) *rem = 0;
        return 0;
    }
    if (d > n) {
        if (rem) *rem = n;
        return 0;
    }
    int shift = 0;
    while ((d << shift) <= n && ((d << shift) & (1ULL << 63)) == 0 && shift < 63) {
        shift++;
    }
    for (int i = shift; i >= 0; i--) {
        uint64_t ds = d << i;
        if (n >= ds) {
            n -= ds;
            q |= (1ULL << i);
        }
    }
    r = n;
    if (rem) *rem = r;
    return q;
}

uint32_t __udivsi3(uint32_t n, uint32_t d) {
    uint32_t q = 0;
    if (d == 0) return 0;
    if (d > n) return 0;
    uint32_t bit = 1u;
    while (d <= n && (d & 0x80000000u) == 0 && (d << 1) <= n) {
        d <<= 1;
        bit <<= 1;
    }
    while (bit) {
        if (n >= d) {
            n -= d;
            q |= bit;
        }
        d >>= 1;
        bit >>= 1;
    }
    return q;
}

uint32_t __umodsi3(uint32_t n, uint32_t d) {
    if (d == 0) return 0;
    if (d > n) return n;
    uint32_t bit = 1u;
    while (d <= n && (d & 0x80000000u) == 0 && (d << 1) <= n) {
        d <<= 1;
        bit <<= 1;
    }
    while (bit) {
        if (n >= d) n -= d;
        d >>= 1;
        bit >>= 1;
    }
    return n;
}

int32_t __divsi3(int32_t a, int32_t b) {
    uint32_t ua = (a < 0) ? (0u - (uint32_t)a) : (uint32_t)a;
    uint32_t ub = (b < 0) ? (0u - (uint32_t)b) : (uint32_t)b;
    uint32_t q = __udivsi3(ua, ub);
    return ((a ^ b) < 0) ? (int32_t)(0u - q) : (int32_t)q;
}

int32_t __modsi3(int32_t a, int32_t b) {
    uint32_t ua = (a < 0) ? (0u - (uint32_t)a) : (uint32_t)a;
    uint32_t ub = (b < 0) ? (0u - (uint32_t)b) : (uint32_t)b;
    uint32_t r = __umodsi3(ua, ub);
    return (a < 0) ? (int32_t)(0u - r) : (int32_t)r;
}

uint64_t __muldi3(uint64_t a, uint64_t b) {
    uint32_t a_lo = (uint32_t)a;
    uint32_t a_hi = (uint32_t)(a >> 32);
    uint32_t b_lo = (uint32_t)b;
    uint32_t b_hi = (uint32_t)(b >> 32);
    /* Schoolbook 16-bit limbs to avoid recursion and handle full 32x32->64. */
    uint32_t a0 = a_lo & 0xffffu, a1 = a_lo >> 16;
    uint32_t b0 = b_lo & 0xffffu, b1 = b_lo >> 16;
    uint32_t p00 = __mulsi3(a0, b0);
    uint32_t p01 = __mulsi3(a0, b1);
    uint32_t p10 = __mulsi3(a1, b0);
    uint32_t p11 = __mulsi3(a1, b1);
    uint32_t mid = (p00 >> 16) + (p01 & 0xffffu) + (p10 & 0xffffu);
    uint32_t lo = (p00 & 0xffffu) | (mid << 16);
    uint32_t hi = p11 + (p01 >> 16) + (p10 >> 16) + (mid >> 16);
    hi += __mulsi3(a_lo, b_hi) + __mulsi3(a_hi, b_lo);
    return ((uint64_t)hi << 32) | lo;
}

uint64_t __ashldi3(uint64_t a, int b) {
    if (b == 0) return a;
    uint32_t lo = (uint32_t)a;
    uint32_t hi = (uint32_t)(a >> 32);
    if (b >= 32) {
        return (uint64_t)(lo << (b - 32)) << 32;
    }
    return ((uint64_t)((hi << b) | (lo >> (32 - b))) << 32) | (lo << b);
}

uint64_t __lshrdi3(uint64_t a, int b) {
    if (b == 0) return a;
    uint32_t lo = (uint32_t)a;
    uint32_t hi = (uint32_t)(a >> 32);
    if (b >= 32) {
        return (uint64_t)(hi >> (b - 32));
    }
    return ((uint64_t)(hi >> b) << 32) | ((lo >> b) | (hi << (32 - b)));
}

int64_t __ashrdi3(int64_t a, int b) {
    if (b == 0) return a;
    uint32_t lo = (uint32_t)(uint64_t)a;
    int32_t hi = (int32_t)((uint64_t)a >> 32);
    if (b >= 32) {
        int32_t rlo = hi >> (b - 32);
        int32_t rhi = hi >> 31;
        return (int64_t)(((uint64_t)(uint32_t)rhi << 32) | (uint32_t)rlo);
    }
    uint32_t rlo = (lo >> b) | ((uint32_t)hi << (32 - b));
    uint32_t rhi = (uint32_t)(hi >> b);
    return (int64_t)(((uint64_t)rhi << 32) | rlo);
}

uint64_t __udivdi3(uint64_t n, uint64_t d) {
    return __udivmoddi4(n, d, 0);
}

uint64_t __umoddi3(uint64_t n, uint64_t d) {
    uint64_t r = 0;
    __udivmoddi4(n, d, &r);
    return r;
}

int64_t __divdi3(int64_t a, int64_t b) {
    uint64_t ua = (a < 0) ? (0ULL - (uint64_t)a) : (uint64_t)a;
    uint64_t ub = (b < 0) ? (0ULL - (uint64_t)b) : (uint64_t)b;
    uint64_t q = __udivmoddi4(ua, ub, 0);
    return ((a ^ b) < 0) ? (int64_t)(0ULL - q) : (int64_t)q;
}

int64_t __moddi3(int64_t a, int64_t b) {
    uint64_t ua = (a < 0) ? (0ULL - (uint64_t)a) : (uint64_t)a;
    uint64_t ub = (b < 0) ? (0ULL - (uint64_t)b) : (uint64_t)b;
    uint64_t r = 0;
    __udivmoddi4(ua, ub, &r);
    return (a < 0) ? (int64_t)(0ULL - r) : (int64_t)r;
}

int __clzsi2(uint32_t x) {
    if (x == 0) return 32;
    int n = 0;
    if ((x & 0xffff0000u) == 0) { n += 16; x <<= 16; }
    if ((x & 0xff000000u) == 0) { n += 8;  x <<= 8;  }
    if ((x & 0xf0000000u) == 0) { n += 4;  x <<= 4;  }
    if ((x & 0xc0000000u) == 0) { n += 2;  x <<= 2;  }
    if ((x & 0x80000000u) == 0) { n += 1; }
    return n;
}

int __ctzsi2(uint32_t x) {
    if (x == 0) return 32;
    int n = 0;
    if ((x & 0x0000ffffu) == 0) { n += 16; x >>= 16; }
    if ((x & 0x000000ffu) == 0) { n += 8;  x >>= 8;  }
    if ((x & 0x0000000fu) == 0) { n += 4;  x >>= 4;  }
    if ((x & 0x00000003u) == 0) { n += 2;  x >>= 2;  }
    if ((x & 0x00000001u) == 0) { n += 1; }
    return n;
}

int __popcountsi2(uint32_t x) {
    int c = 0;
    while (x) {
        c += (int)(x & 1u);
        x >>= 1;
    }
    return c;
}
