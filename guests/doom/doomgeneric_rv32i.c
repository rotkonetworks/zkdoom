/*
 * doomgeneric platform layer for ligerito-vm (pure RV32I ELF32).
 *
 * Host calling convention via _start:
 *   a0 = cmd (0 = zk_init(iwad_ptr, iwad_len), 1 = zk_tic(keymask))
 *   a1 = arg1
 *   a2 = arg2
 *   sp = top of host-allocated flat RAM
 * Returns result in a0 and halts via ECALL (Instr::Halt).
 */
#include <stdint.h>
#include <stddef.h>
#include "doomgeneric.h"
#include "doomkeys.h"
#include "i_video.h"

extern struct color colors[256];
extern char pvm_console[4096];
extern unsigned pvm_console_len;

const unsigned char *rv32i_iwad_ptr;
size_t rv32i_iwad_len;

typedef struct {
    uint32_t fb_ptr;
    uint32_t colors_ptr;
    uint32_t width;
    uint32_t height;
    uint32_t console_ptr;
    uint32_t console_len_ptr;
} Rv32iDoomInfo;

static Rv32iDoomInfo g_info;
static uint32_t clock_ms = 1000;
static uint32_t tics;
static uint32_t prev_mask;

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
    *key = kq_key[kq_tail & 63u];
    *pressed = kq_down[kq_tail & 63u];
    kq_tail++;
    return 1;
}
void DG_SetWindowTitle(const char *title) { (void)title; }

uint32_t zk_init(uint32_t iwad_ptr, uint32_t iwad_len) {
    rv32i_iwad_ptr = (const unsigned char *)(uintptr_t)iwad_ptr;
    rv32i_iwad_len = (size_t)iwad_len;
    static char *argv[] = { "doom", "-iwad", "doom1.wad", "-mb", "8", 0 };
    doomgeneric_Create(5, argv);
    g_info.fb_ptr = (uint32_t)(uintptr_t)DG_ScreenBuffer;
    g_info.colors_ptr = (uint32_t)(uintptr_t)&colors[0];
    g_info.width = DOOMGENERIC_RESX;
    g_info.height = DOOMGENERIC_RESY;
    g_info.console_ptr = (uint32_t)(uintptr_t)&pvm_console[0];
    g_info.console_len_ptr = (uint32_t)(uintptr_t)&pvm_console_len;
    return (uint32_t)(uintptr_t)&g_info;
}

uint32_t zk_tic(uint32_t mask) {
    uint32_t changed = mask ^ prev_mask;
    for (int b = 0; b < 16; b++) {
        if ((changed >> b) & 1u) {
            kq_key[kq_head & 63u] = key_of_bit[b];
            kq_down[kq_head & 63u] = (unsigned char)((mask >> b) & 1u);
            kq_head++;
        }
    }
    prev_mask = mask;
    tics++;
    uint32_t target = 1000u + (tics * 1000u + 34u) / 35u;
    if (clock_ms < target) clock_ms = target;
    doomgeneric_Tick();

    /* 32-bit FNV-1a hash over the 320x200 8-bit framebuffer (16,000 aligned u32 words). */
    uint32_t h = 2166136261u;
    const uint32_t *p = (const uint32_t *)DG_ScreenBuffer;
    for (int i = 0; i < (DOOMGENERIC_RESX * DOOMGENERIC_RESY * (int)sizeof(pixel_t)) / 4; i++) {
        h = (h ^ p[i]) * 16777619u;
    }
    return h;
}

__asm__(
    ".section .text.entry,\"ax\",@progbits\n"
    ".globl _start\n"
    ".balign 4\n"
    "_start:\n"
    "  beqz a0, 1f\n"
    "  mv a0, a1\n"
    "  call zk_tic\n"
    "  ecall\n"
    "1:\n"
    "  mv a0, a1\n"
    "  mv a1, a2\n"
    "  call zk_init\n"
    "  ecall\n"
);
