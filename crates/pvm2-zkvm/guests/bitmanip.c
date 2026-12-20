/* zkVM test guest: every Zbb / Zba / Zbs / Zicond instruction PVM2 supports. */
typedef unsigned char u8;
typedef unsigned long long u64;

#define ARCH ".option push\n.option arch, +zbb, +zba, +zbs, +zicond\n"
#define END "\n.option pop"
#define R2(name) R2M(name, #name)
#define R2M(name, mn) static inline u64 name##_(u64 a, u64 b) { u64 r; __asm__ volatile(ARCH mn " %0, %1, %2" END : "=r"(r) : "r"(a), "r"(b)); return r; }
#define R1(name) R1M(name, #name)
#define R1M(name, mn) static inline u64 name##_(u64 a) { u64 r; __asm__ volatile(ARCH mn " %0, %1" END : "=r"(r) : "r"(a)); return r; }
#define RI(name, imm) RIM(name, #name, imm)
#define RIM(name, mn, imm) static inline u64 name##_##imm(u64 a) { u64 r; __asm__ volatile(ARCH mn " %0, %1, " #imm END : "=r"(r) : "r"(a)); return r; }

R1(clz) R1(clzw) R1(ctz) R1(ctzw) R1(cpop) R1(cpopw)
R1M(sext_b, "sext.b") R1M(sext_h, "sext.h") R1(rev8) R1M(orc_b, "orc.b")
R2(min) R2(minu) R2(max) R2(maxu) R2(andn) R2(orn) R2(xnor)
R2(rol) R2(ror) R2(rolw) R2(rorw)
R2(sh1add) R2(sh2add) R2(sh3add) R2M(sh1add_uw, "sh1add.uw") R2M(sh2add_uw, "sh2add.uw") R2M(sh3add_uw, "sh3add.uw") R2M(add_uw, "add.uw")
R2(bclr) R2(bset) R2(binv) R2(bext) R2M(czero_eqz, "czero.eqz") R2M(czero_nez, "czero.nez")
RI(rori, 13) RI(rori, 63) RI(roriw, 7) RI(roriw, 31) RIM(slli_uw, "slli.uw", 5) RIM(slli_uw, "slli.uw", 20)
RI(bclri, 3) RI(bseti, 62) RI(binvi, 33) RI(bexti, 63)

__attribute__((noinline)) u64 zb_kernel(u64 x, u64 y) {
    static const u64 sp[] = {0, 1, (u64)-1, 0x8000000000000000ULL, 0x00000000ffffffffULL,
                             0x0000000080000000ULL, 0x00ff00ff00000000ULL, 0x40, 77, 0x1234567890abcdefULL};
    u64 vals[12];
    vals[0] = x; vals[1] = y;
    for (int i = 0; i < 10; i++) vals[2 + i] = sp[i];
    u64 acc = 0;
    for (int i = 0; i < 12; i++) {
        u64 a = vals[i] ^ (acc & 0x3f00);
        u64 b = vals[(i + 5) % 12];
        acc += clz_(a) + clzw_(a) + ctz_(a) + ctzw_(a) + cpop_(a) + cpopw_(a);
        acc ^= sext_b_(a) + sext_h_(a) + rev8_(a) + orc_b_(a);
        acc += min_(a, b) ^ minu_(a, b) ^ max_(a, b) ^ maxu_(a, b);
        acc ^= andn_(a, b) + orn_(a, b) + xnor_(a, b);
        acc += rol_(a, b) ^ ror_(a, b) ^ rolw_(a, b) ^ rorw_(a, b);
        acc ^= sh1add_(a, b) + sh2add_(a, b) + sh3add_(a, b);
        acc += sh1add_uw_(a, b) ^ sh2add_uw_(a, b) ^ sh3add_uw_(a, b) ^ add_uw_(a, b);
        acc ^= bclr_(a, b) + bset_(a, b) + binv_(a, b) + bext_(a, b);
        acc += czero_eqz_(a, b & (i & 1 ? 0 : -1ULL)) ^ czero_nez_(a, b & (i & 2 ? 0 : -1ULL));
        acc ^= rori_13(a) + rori_63(a) + roriw_7(a) + roriw_31(a) + slli_uw_5(a) + slli_uw_20(a);
        acc += bclri_3(a) ^ bseti_62(a) ^ binvi_33(a) ^ bexti_63(a);
    }
    return acc;
}

typedef struct { void (*fn_ptr)(void); u8 index; u8 arg_registers; u8 arg_meta; u8 _pad[5]; } NubEndpointDescriptor;
__asm__(
    ".text\n"
    ".global __nub_rt_ep_0_trampoline\n"
    "__nub_rt_ep_0_trampoline:\n"
    "call zb_kernel\n"
    "li t0, 0\n"
    "ecall\n"
    ".word 0x0000000b\n"
);
extern void __nub_rt_ep_0_trampoline(void);
__attribute__((section(".nub.endpoints"), used, retain))
static const NubEndpointDescriptor __NUB_EP_0 = { __nub_rt_ep_0_trampoline, 0, 2, 0, {0} };
