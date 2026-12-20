/*
 * zkVM test guest: exercises every non-M RV64EM instruction class the zkVM constrains —
 * 64/32-bit ALU (reg & imm), shifts, set-less-than, all branch kinds, jal/jalr (indirect
 * calls), lui/auipc, loads/stores of every width & signedness (aligned and unaligned,
 * including word-straddling accesses), read-only data and code reads.
 * No multiply/divide (compiled with -march=rv64em but written to avoid M).
 */
typedef unsigned char u8;
typedef signed char i8;
typedef unsigned short u16;
typedef short i16;
typedef unsigned int u32;
typedef int i32;
typedef unsigned long long u64;
typedef long long i64;

static u8 buf[64];
static const u64 rodata[4] = {0x0123456789abcdefULL, 0xfedcba9876543210ULL, 7, 0x8000000000000000ULL};

static inline u64 ld_unaligned(const u8 *p) { u64 v; __asm__ volatile("ld %0, 0(%1)" : "=r"(v) : "r"(p)); return v; }
static inline i64 lw_unaligned(const u8 *p) { i64 v; __asm__ volatile("lw %0, 0(%1)" : "=r"(v) : "r"(p)); return v; }
static inline u64 lhu_unaligned(const u8 *p) { u64 v; __asm__ volatile("lhu %0, 0(%1)" : "=r"(v) : "r"(p)); return v; }
static inline void sd_unaligned(u8 *p, u64 v) { __asm__ volatile("sd %1, 0(%0)" :: "r"(p), "r"(v) : "memory"); }
static inline void sw_unaligned(u8 *p, u64 v) { __asm__ volatile("sw %1, 0(%0)" :: "r"(p), "r"(v) : "memory"); }
static inline void sh_unaligned(u8 *p, u64 v) { __asm__ volatile("sh %1, 0(%0)" :: "r"(p), "r"(v) : "memory"); }

__attribute__((noinline)) static u64 f_add(u64 a, u64 b) { return a + b; }
__attribute__((noinline)) static u64 f_xor(u64 a, u64 b) { return (a ^ b) + 1; }
typedef u64 (*binop)(u64, u64);

__attribute__((noinline)) u64 kernel(u64 x, u64 y) {
    u64 acc = x;
    binop ops[2] = {f_add, f_xor};
    for (u32 i = 0; i < 12; i++) {
        u64 v = acc ^ (y << (i & 7));
        acc += v >> 3;
        acc ^= (u64)((i64)acc >> (i & 31));
        acc = ops[i & 1](acc, rodata[i & 3]);
        i32 w = (i32)acc + (i32)y;
        acc += (u64)(i64)(w << (i & 15)) + (u64)(u32)((u32)w >> 3) + (u64)(i64)(w >> 5);
        acc -= (u64)((i32)acc - (i32)i);
        if ((i64)acc < (i64)y) acc |= 0x10;
        if (acc < y) acc &= ~0x3ULL;
        if (acc == y) acc += 5;
        if ((i64)acc >= 0) acc ^= 0xff00;
        if (acc >= 0x1000) acc += 0x700;
        acc += ((i64)acc < -7) + (acc < 77);
        buf[i & 63] = (u8)acc;
        ((u16 *)buf)[(i + 3) & 31] = (u16)(acc >> 8);
        ((u32 *)buf)[(i + 5) & 15] = (u32)(acc >> 16);
        ((u64 *)buf)[(i + 2) & 7] = acc;
    }
    /* signed/unsigned narrow loads */
    acc += (u64)(i64)(i8)buf[3] + (u64)buf[5];
    acc += (u64)(i64)((i16 *)buf)[4] + (u64)((u16 *)buf)[6];
    acc += (u64)(i64)((i32 *)buf)[3] + (u64)((u32 *)buf)[5];
    /* unaligned, including word-straddling accesses */
    sd_unaligned(buf + 13, acc);
    sw_unaligned(buf + 7, acc >> 7);
    sh_unaligned(buf + 31, acc >> 13);
    acc ^= ld_unaligned(buf + 11) + (u64)lw_unaligned(buf + 6) + lhu_unaligned(buf + 31);
    acc += ld_unaligned(buf + 1);
    return acc;
}

__attribute__((noinline)) u64 loop_sum(u64 n) {
    u64 s = 0;
    for (u64 i = 0; i < n; i++) s += i ^ (s >> 1);
    return s;
}

/* ---- PVM2 endpoints ---- */
typedef struct { void (*fn_ptr)(void); u8 index; u8 arg_registers; u8 arg_meta; u8 _pad[5]; } NubEndpointDescriptor;
__asm__(
    ".text\n"
    ".global __nub_rt_ep_0_trampoline\n"
    "__nub_rt_ep_0_trampoline:\n"
    "call kernel\n"
    "li t0, 0\n"
    "ecall\n"
    ".word 0x0000000b\n"
    ".global __nub_rt_ep_1_trampoline\n"
    "__nub_rt_ep_1_trampoline:\n"
    "call loop_sum\n"
    "li t0, 0\n"
    "ecall\n"
    ".word 0x0000000b\n"
);
extern void __nub_rt_ep_0_trampoline(void);
extern void __nub_rt_ep_1_trampoline(void);
__attribute__((section(".nub.endpoints"), used, retain))
static const NubEndpointDescriptor __NUB_EP_0 = { __nub_rt_ep_0_trampoline, 0, 2, 0, {0} };
__attribute__((section(".nub.endpoints"), used, retain))
static const NubEndpointDescriptor __NUB_EP_1 = { __nub_rt_ep_1_trampoline, 1, 1, 0, {0} };
