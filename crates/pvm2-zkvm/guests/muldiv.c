/* zkVM test guest: every RV64M instruction, including divide-by-zero and overflow cases. */
typedef unsigned char u8;
typedef unsigned long long u64;
typedef long long i64;

#define OP(name) static inline u64 name(u64 a, u64 b) { u64 r; __asm__ volatile(#name " %0, %1, %2" : "=r"(r) : "r"(a), "r"(b)); return r; }
OP(mul) OP(mulh) OP(mulhsu) OP(mulhu) OP(mulw)
OP(div) OP(divu) OP(rem) OP(remu) OP(divw) OP(divuw) OP(remw) OP(remuw)

typedef u64 (*binop)(u64, u64);

__attribute__((noinline)) u64 md_kernel(u64 x, u64 y) {
    static const u64 specials[] = {
        0, 1, (u64)-1, 0x8000000000000000ULL, 0x7fffffffffffffffULL,
        0x80000000ULL, 0xffffffff80000000ULL, 0x7fffffffULL, 3, (u64)-7,
    };
    u64 acc = 0;
    u64 vals[12];
    vals[0] = x; vals[1] = y;
    for (int i = 0; i < 10; i++) vals[2 + i] = specials[i];
    for (int i = 0; i < 12; i++) {
        for (int j = 0; j < 12; j += 3) {
            u64 a = vals[i] ^ (acc & 0xff), b = vals[(i + j) % 12];
            acc += mul(a, b);
            acc ^= mulh(a, b);
            acc += mulhsu(a, b);
            acc ^= mulhu(a, b);
            acc += mulw(a, b);
            acc ^= div(a, b);
            acc += divu(a, b);
            acc ^= rem(a, b);
            acc += remu(a, b);
            acc ^= divw(a, b);
            acc += divuw(a, b);
            acc ^= remw(a, b);
            acc += remuw(a, b);
        }
    }
    /* explicit edge cases */
    acc += div(0x8000000000000000ULL, (u64)-1) + rem(0x8000000000000000ULL, (u64)-1);
    acc ^= divw(0x80000000ULL, (u64)-1) + remw(0x80000000ULL, (u64)-1);
    acc += div(x, 0) + divu(x, 0) + rem(x, 0) + remu(x, 0);
    acc ^= divw(x, 0) + divuw(x, 0) + remw(x, 0) + remuw(x, 0);
    return acc;
}

typedef struct { void (*fn_ptr)(void); u8 index; u8 arg_registers; u8 arg_meta; u8 _pad[5]; } NubEndpointDescriptor;
__asm__(
    ".text\n"
    ".global __nub_rt_ep_0_trampoline\n"
    "__nub_rt_ep_0_trampoline:\n"
    "call md_kernel\n"
    "li t0, 0\n"
    "ecall\n"
    ".word 0x0000000b\n"
);
extern void __nub_rt_ep_0_trampoline(void);
__attribute__((section(".nub.endpoints"), used, retain))
static const NubEndpointDescriptor __NUB_EP_0 = { __nub_rt_ep_0_trampoline, 0, 2, 0, {0} };
