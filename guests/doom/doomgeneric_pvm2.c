/*
 * doomgeneric platform layer for PVM2 (zkDOOM).
 *
 * Deterministic: time advances only per tic (35 Hz) or when the engine sleeps; input is a
 * key bitmask passed to the tic endpoint; the IWAD is embedded in read-only data; the
 * framebuffer (320x200, 8-bit palette indices) and palette live in guest memory.
 *
 * Endpoints:
 *   0: zk_init()            -> D_DoomMain (loads the WAD, starts the game); returns &DG_ScreenBuffer
 *   1: zk_tic(keymask)      -> one 35 Hz tic + render; returns a 64-bit hash of the frame
 */
#include <stdint.h>
#include "doomgeneric.h"
#include "doomkeys.h"

typedef unsigned long long u64;

__asm__(".section .data.iwad,\"aw\",@progbits\n"
        ".balign 8\n"
        ".global pvm_iwad\n"
        "pvm_iwad:\n"
        ".incbin \"" PVM_IWAD_PATH "\"\n"
        ".global pvm_iwad_end\n"
        "pvm_iwad_end:\n"
        ".text\n");

static uint32_t clock_ms = 1000;
static uint32_t tics;
static u64 prev_mask;

/* key queue */
static unsigned char kq_key[64];
static unsigned char kq_down[64];
static unsigned kq_head, kq_tail;

static const unsigned char key_of_bit[16] = {
    KEY_UPARROW, KEY_DOWNARROW, KEY_LEFTARROW, KEY_RIGHTARROW,
    KEY_FIRE, KEY_USE, KEY_STRAFE_L, KEY_STRAFE_R,
    KEY_ENTER, KEY_ESCAPE, KEY_RSHIFT, 'y',
    '1', '2', '3', KEY_TAB,
};

void DG_Init(void) {}
void DG_DrawFrame(void) {}
void DG_SleepMs(uint32_t ms) { clock_ms += ms; }
uint32_t DG_GetTicksMs(void) { return clock_ms; }
int DG_GetKey(int *pressed, unsigned char *key) {
    if (kq_head == kq_tail) return 0;
    *key = kq_key[kq_tail % 64];
    *pressed = kq_down[kq_tail % 64];
    kq_tail++;
    return 1;
}
void DG_SetWindowTitle(const char *title) { (void)title; }

u64 zk_init(void) {
    static char *argv[] = { "doom", "-iwad", "doom1.wad", "-mb", "8", 0 };
    doomgeneric_Create(5, argv);
    return (u64)(uintptr_t)DG_ScreenBuffer;
}

u64 zk_tic(u64 mask) {
    u64 changed = mask ^ prev_mask;
    for (int b = 0; b < 16; b++) {
        if ((changed >> b) & 1) {
            kq_key[kq_head % 64] = key_of_bit[b];
            kq_down[kq_head % 64] = (mask >> b) & 1;
            kq_head++;
        }
    }
    prev_mask = mask;
    tics++;
    uint32_t target = 1000 + (tics * 1000 + 34) / 35;
    if (clock_ms < target) clock_ms = target;
    doomgeneric_Tick();
    /* FNV-1a-style hash over the frame, one 64-bit word per step (the frame is 8-byte
     * aligned and a multiple of 8 bytes) */
    u64 h = 1469598103934665603ULL;
    const u64 *p = (const u64 *)DG_ScreenBuffer;
    for (int i = 0; i < DOOMGENERIC_RESX * DOOMGENERIC_RESY * (int)sizeof(pixel_t) / 8; i++) {
        h = (h ^ p[i]) * 1099511628211ULL;
    }
    return h;
}

/* ---- PVM2 endpoints ---- */
typedef struct { void (*fn_ptr)(void); unsigned char index, arg_registers, arg_meta, _pad[5]; } NubEndpointDescriptor;
__asm__(".text\n"
        ".global __nub_rt_ep_0_trampoline\n"
        "__nub_rt_ep_0_trampoline:\n"
        "call zk_init\n"
        "li t0, 0\n"
        "ecall\n"
        ".word 0x0000000b\n"
        ".global __nub_rt_ep_1_trampoline\n"
        "__nub_rt_ep_1_trampoline:\n"
        "call zk_tic\n"
        "li t0, 0\n"
        "ecall\n"
        ".word 0x0000000b\n");
extern void __nub_rt_ep_0_trampoline(void);
extern void __nub_rt_ep_1_trampoline(void);
__attribute__((section(".nub.endpoints"), used, retain))
static const NubEndpointDescriptor __NUB_EP_0 = { __nub_rt_ep_0_trampoline, 0, 0, 0, {0} };
__attribute__((section(".nub.endpoints"), used, retain))
static const NubEndpointDescriptor __NUB_EP_1 = { __nub_rt_ep_1_trampoline, 1, 1, 0, {0} };
