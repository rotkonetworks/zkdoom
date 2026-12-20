/* zkVM test guest: host calls (ecalli k, ecall.jar) that return values and write guest memory,
 * and an endpoint that terminates with `trap`. */
typedef unsigned char u8;
typedef unsigned long long u64;

static u8 buf[96];

#define ECALLI(k) ".word " #k " << 20 | 0x200b"
static inline u64 host1(u64 x) { register u64 a0 asm("a0") = x; __asm__ volatile(ECALLI(1) : "+r"(a0) :: "memory"); return a0; }
static inline void host_fill(u8 *p, u64 len, u64 seed) {
    register u64 a0 asm("a0") = (u64)p; register u64 a1 asm("a1") = len; register u64 a2 asm("a2") = seed;
    __asm__ volatile(ECALLI(2) : "+r"(a0) : "r"(a1), "r"(a2) : "memory");
}
static inline u64 jar(void) { register u64 a0 asm("a0") = 0; __asm__ volatile(".word 0x0000100b" : "+r"(a0) :: "memory"); return a0; }

__attribute__((noinline)) u64 host_demo(u64 x) {
    u64 acc = host1(x);
    host_fill(buf + 3, 40, acc);          /* unaligned span of words */
    for (int i = 0; i < 48; i++) acc += buf[i] ^ (acc >> 3);
    acc ^= host1(acc) + jar();
    host_fill(buf + 50, 9, acc);
    buf[0] = (u8)acc;                       /* guest store after host write, same word */
    for (int i = 0; i < 64; i++) acc += buf[i];
    return acc;
}

__attribute__((noinline)) u64 trap_demo(u64 x) {
    u64 acc = x;
    for (int i = 0; i < 10; i++) acc = acc * 5 + i;
    buf[7] = (u8)acc;
    __asm__ volatile(".word 0x0000000b" ::: "memory"); /* trap */
    return acc;
}

typedef struct { void (*fn_ptr)(void); u8 index; u8 arg_registers; u8 arg_meta; u8 _pad[5]; } NubEndpointDescriptor;
__asm__(
    ".text\n"
    ".global __nub_rt_ep_0_trampoline\n"
    "__nub_rt_ep_0_trampoline:\n"
    "call host_demo\n"
    "li t0, 0\n"
    "ecall\n"
    ".word 0x0000000b\n"
    ".global __nub_rt_ep_1_trampoline\n"
    "__nub_rt_ep_1_trampoline:\n"
    "call trap_demo\n"
    "li t0, 0\n"
    "ecall\n"
    ".word 0x0000000b\n"
);
extern void __nub_rt_ep_0_trampoline(void);
extern void __nub_rt_ep_1_trampoline(void);
__attribute__((section(".nub.endpoints"), used, retain))
static const NubEndpointDescriptor __NUB_EP_0 = { __nub_rt_ep_0_trampoline, 0, 1, 0, {0} };
__attribute__((section(".nub.endpoints"), used, retain))
static const NubEndpointDescriptor __NUB_EP_1 = { __nub_rt_ep_1_trampoline, 1, 1, 0, {0} };
