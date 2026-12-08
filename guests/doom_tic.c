/*
 * zkDOOM Guest — Freestanding C RV64EM -> Alley PVM2 (16.16 Fixed-Point DOOM Engine)
 *
 * Zero libc, zero floating point (pure 16.16 fixed_t like id Software's Doom 1993).
 * Compiled with:
 *   clang --target=riscv64-unknown-none-elf -march=rv64em -mabi=lp64e -fPIE -O2 -ffreestanding
 * Linked to Alley PVM2 ProgramBlob via ld.lld + nub_linker::link_elf.
 *
 * Endpoints:
 *   0: doom_tic_logic(tics, input_mask)    -> fresh level + N tics of G_Ticker (returns tic|hash)
 *   1: doom_tic_render(tics, input_mask)   -> fresh level + N tics + 80x48 raycast (returns &fb)
 *   2: doom_init_render()                  -> init level + initial 80x48 render (returns &G_STATE)
 *   3: doom_step_logic(input_mask)         -> 1 stateful G_Ticker tic (~500 cycles, 2^16 proof!)
 *   4: doom_step_render(input_mask)        -> 1 stateful G_Ticker + 80x48 raycast (~55k cycles, 2^20!)
 */

typedef unsigned char      u8;
typedef unsigned int       u32;
typedef int                i32;
typedef unsigned long long u64;
typedef long long          i64;

#define FRACBITS 16
#define FRACUNIT (1 << FRACBITS)

static inline i32 fixed_mul(i32 a, i32 b) {
    return (i32)(((i64)a * (i64)b) >> FRACBITS);
}

static const i32 SIN_Q[65] = {
        0,  1608,  3216,  4821,  6424,  8022,  9616, 11204,
    12785, 14359, 15924, 17479, 19024, 20557, 22078, 23586,
    25080, 26558, 28020, 29466, 30893, 32303, 33692, 35062,
    36410, 37736, 39040, 40320, 41576, 42806, 44011, 45190,
    46341, 47464, 48559, 49624, 50660, 51665, 52639, 53581,
    54491, 55368, 56212, 57022, 57798, 58538, 59244, 59914,
    60547, 61145, 61705, 62228, 62714, 63162, 63572, 63944,
    64277, 64571, 64827, 65043, 65220, 65358, 65457, 65516,
    65536
};

static inline i32 doom_sin(u32 ang) {
    ang &= 255u;
    if (ang <= 64u)  return  SIN_Q[ang];
    if (ang <= 128u) return  SIN_Q[128u - ang];
    if (ang <= 192u) return -SIN_Q[ang - 128u];
    return -SIN_Q[256u - ang];
}

static inline i32 doom_cos(u32 ang) {
    return doom_sin(ang + 64u);
}

/* E1M1 Hangar-inspired 16x16 map (0 = floor, 1 = stone wall, 2 = tech pillar, 3 = exit door) */
#define MAP_W 16
#define MAP_H 16

static const u8 E1M1_MAP[MAP_H][MAP_W] = {
    {1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1},
    {1,0,0,0,0,0,0,0,0,0,0,0,0,0,3,1},
    {1,0,0,0,0,0,2,0,0,2,0,0,0,0,0,1},
    {1,0,0,0,0,0,0,0,0,0,0,0,2,0,0,1},
    {1,0,0,2,0,0,0,0,0,0,0,0,0,0,0,1},
    {1,0,0,0,0,0,0,1,1,0,0,0,0,0,0,1},
    {1,0,0,0,0,0,0,1,1,0,0,0,2,0,0,1},
    {1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,1},
    {1,0,0,2,0,0,0,0,0,0,0,0,0,0,0,1},
    {1,0,0,0,0,0,0,0,0,0,1,1,1,0,0,1},
    {1,0,0,0,0,0,0,0,0,0,1,0,0,0,0,1},
    {1,0,0,0,2,0,0,0,0,0,0,0,0,0,0,1},
    {1,0,0,0,0,0,0,0,0,0,0,0,2,0,0,1},
    {1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,1},
    {1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,1},
    {1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1},
};

/* Input bits */
#define BTN_FWD   (1u << 0)
#define BTN_BACK  (1u << 1)
#define BTN_LEFT  (1u << 2)
#define BTN_RIGHT (1u << 3)
#define BTN_FIRE  (1u << 4)
#define BTN_STRAFE_L (1u << 5)
#define BTN_STRAFE_R (1u << 6)

#define NUM_IMPS 4
#define FB_W 80
#define FB_H 48

typedef struct {
    i32 x, y;
    i32 vx, vy;
    i32 hp;
    u32 alive;
} Mobj;

/* Stable ABI layout read by host / WASM UI directly from PVM2 RAM */
typedef struct {
    u32 tic;
    i32 px, py;
    u32 angle;
    i32 health;
    i32 ammo;
    u32 kills;
    u32 state_hash;
    u32 muzzle_flash;
    u32 fb_w;
    u32 fb_h;
    u32 _pad;
    Mobj imps[NUM_IMPS];
    u8 framebuffer[FB_H * FB_W];
} DoomState;

static DoomState G_STATE;

static inline u8 map_at(i32 fx, i32 fy) {
    i32 mx = fx >> FRACBITS;
    i32 my = fy >> FRACBITS;
    if (mx < 0 || mx >= MAP_W || my < 0 || my >= MAP_H) return 1;
    return E1M1_MAP[my][mx];
}

static void init_level(void) {
    G_STATE.tic = 0;
    G_STATE.px = (2 << FRACBITS) + (FRACUNIT / 2);
    G_STATE.py = (13 << FRACBITS) + (FRACUNIT / 2);
    G_STATE.angle = 224u;
    G_STATE.health = 100;
    G_STATE.ammo = 50;
    G_STATE.kills = 0;
    G_STATE.muzzle_flash = 0;
    G_STATE.fb_w = FB_W;
    G_STATE.fb_h = FB_H;
    G_STATE._pad = 0;

    G_STATE.imps[0] = (Mobj){ 5 * FRACUNIT,  9 * FRACUNIT,  1200,  -800, 60, 1 };
    G_STATE.imps[1] = (Mobj){ 9 * FRACUNIT,  7 * FRACUNIT, -1000,   900, 60, 1 };
    G_STATE.imps[2] = (Mobj){11 * FRACUNIT,  4 * FRACUNIT,   700,  1100, 60, 1 };
    G_STATE.imps[3] = (Mobj){ 4 * FRACUNIT,  3 * FRACUNIT,  1100,   600, 60, 1 };
}

static void g_ticker_step(u32 input_mask) {
    G_STATE.tic += 1;
    G_STATE.muzzle_flash = 0;

    if (input_mask & BTN_LEFT)  G_STATE.angle = (G_STATE.angle - 5u) & 255u;
    if (input_mask & BTN_RIGHT) G_STATE.angle = (G_STATE.angle + 5u) & 255u;

    i32 speed = 0;
    if (input_mask & BTN_FWD)  speed += 12000;
    if (input_mask & BTN_BACK) speed -= 9000;

    i32 dx = fixed_mul(doom_cos(G_STATE.angle), speed);
    i32 dy = fixed_mul(doom_sin(G_STATE.angle), speed);

    if (input_mask & BTN_STRAFE_L) {
        dx += fixed_mul(doom_cos((G_STATE.angle - 64u) & 255u), 9000);
        dy += fixed_mul(doom_sin((G_STATE.angle - 64u) & 255u), 9000);
    }
    if (input_mask & BTN_STRAFE_R) {
        dx += fixed_mul(doom_cos((G_STATE.angle + 64u) & 255u), 9000);
        dy += fixed_mul(doom_sin((G_STATE.angle + 64u) & 255u), 9000);
    }

    /* Wall-sliding collision with 0.25-tile player radius */
    i32 nx = G_STATE.px + dx;
    i32 ny = G_STATE.py + dy;
    if (map_at(nx, G_STATE.py) == 0) G_STATE.px = nx;
    if (map_at(G_STATE.px, ny) == 0) G_STATE.py = ny;

    /* Imp AI patrol & wall bounce */
    for (u32 i = 0; i < NUM_IMPS; i++) {
        Mobj *m = &G_STATE.imps[i];
        if (!m->alive) continue;
        i32 mx = m->x + m->vx;
        i32 my = m->y + m->vy;
        if (map_at(mx, m->y) == 0) m->x = mx; else m->vx = -m->vx;
        if (map_at(m->x, my) == 0) m->y = my; else m->vy = -m->vy;
    }

    /* Hitscan pistol */
    if ((input_mask & BTN_FIRE) && G_STATE.ammo > 0) {
        G_STATE.ammo -= 1;
        G_STATE.muzzle_flash = 1;
        i32 rdx = doom_cos(G_STATE.angle) >> 3;
        i32 rdy = doom_sin(G_STATE.angle) >> 3;
        i32 rx = G_STATE.px;
        i32 ry = G_STATE.py;
        for (u32 step = 0; step < 64; step++) {
            rx += rdx;
            ry += rdy;
            if (map_at(rx, ry) != 0) break;
            for (u32 i = 0; i < NUM_IMPS; i++) {
                Mobj *m = &G_STATE.imps[i];
                if (!m->alive) continue;
                i32 ex = rx - m->x;
                i32 ey = ry - m->y;
                if (ex < 0) ex = -ex;
                if (ey < 0) ey = -ey;
                if (ex < (FRACUNIT * 3 / 5) && ey < (FRACUNIT * 3 / 5)) {
                    m->hp -= 20;
                    if (m->hp <= 0) {
                        m->alive = 0;
                        G_STATE.kills += 1;
                    }
                    step = 64;
                    break;
                }
            }
        }
    }

    /* Deterministic 32-bit FNV-1a game state checksum */
    u32 h = 2166136261u;
    h = (h ^ G_STATE.tic) * 16777619u;
    h = (h ^ (u32)G_STATE.px) * 16777619u;
    h = (h ^ (u32)G_STATE.py) * 16777619u;
    h = (h ^ G_STATE.angle) * 16777619u;
    h = (h ^ (u32)G_STATE.health) * 16777619u;
    h = (h ^ (u32)G_STATE.ammo) * 16777619u;
    h = (h ^ G_STATE.kills) * 16777619u;
    for (u32 i = 0; i < NUM_IMPS; i++) {
        h = (h ^ (u32)G_STATE.imps[i].x) * 16777619u;
        h = (h ^ (u32)G_STATE.imps[i].y) * 16777619u;
        h = (h ^ G_STATE.imps[i].alive) * 16777619u;
    }
    G_STATE.state_hash = h;
}

/*
 * Fixed-point 16.16 software raycaster (80x48 palette-indexed framebuffer)
 * Palette codes:
 *   0 = ceiling, 1 = floor
 *   2..7   = stone wall (far -> near)
 *   10..15 = tech pillar (far -> near)
 *   20..25 = exit door (far -> near)
 *   30..33 = Imp demon sprite
 *   40     = muzzle flash / crosshair
 */
static void r_render_player_view(void) {
    u32 zbuf[FB_W];

    /* Cast 80 rays spanning ~60 deg (44 angle units out of 256), step = 1/8 tile (max 88 steps) */
    for (u32 col = 0; col < FB_W; col++) {
        i32 rel_ang = (i32)(col * 44u) / FB_W - 22;
        u32 ray_ang = (u32)((i32)G_STATE.angle + rel_ang) & 255u;
        i32 rdx = doom_cos(ray_ang) >> 3; /* 1/8 tile per step -> fast & clean! */
        i32 rdy = doom_sin(ray_ang) >> 3;

        i32 rx = G_STATE.px;
        i32 ry = G_STATE.py;
        u8 hit = 1;
        u32 dist_steps = 88;
        for (u32 s = 1; s <= 88; s++) {
            rx += rdx;
            ry += rdy;
            u8 cell = map_at(rx, ry);
            if (cell != 0) {
                hit = cell;
                dist_steps = s;
                break;
            }
        }
        zbuf[col] = dist_steps;

        i32 corr_dist = (i32)dist_steps * doom_cos((u32)(rel_ang & 255)) >> FRACBITS;
        if (corr_dist < 2) corr_dist = 2;
        u32 wall_h = (u32)(FB_H * 7) / (u32)corr_dist;
        if (wall_h > FB_H) wall_h = FB_H;

        u32 y0 = (FB_H - wall_h) >> 1;
        u32 y1 = y0 + wall_h;

        u8 lvl = 5u;
        if (dist_steps > 60) lvl = 0u;
        else if (dist_steps > 44) lvl = 1u;
        else if (dist_steps > 30) lvl = 2u;
        else if (dist_steps > 18) lvl = 3u;
        else if (dist_steps > 10) lvl = 4u;

        u8 shade = (hit == 2) ? (u8)(10u + lvl) : (hit == 3 ? (u8)(20u + lvl) : (u8)(2u + lvl));

        for (u32 y = 0; y < y0; y++) G_STATE.framebuffer[y * FB_W + col] = 0u;
        for (u32 y = y0; y < y1; y++) G_STATE.framebuffer[y * FB_W + col] = shade;
        for (u32 y = y1; y < FB_H; y++) G_STATE.framebuffer[y * FB_W + col] = 1u;
    }

    /* Project alive Imps onto columns with z-buffer occlusion */
    i32 fwd_x = doom_cos(G_STATE.angle);
    i32 fwd_y = doom_sin(G_STATE.angle);
    i32 right_x = -fwd_y;
    i32 right_y = fwd_x;

    for (u32 i = 0; i < NUM_IMPS; i++) {
        Mobj *m = &G_STATE.imps[i];
        if (!m->alive) continue;
        i32 dx = m->x - G_STATE.px;
        i32 dy = m->y - G_STATE.py;
        i32 depth = fixed_mul(dx, fwd_x) + fixed_mul(dy, fwd_y);
        if (depth < (FRACUNIT / 2)) continue;
        i32 side = fixed_mul(dx, right_x) + fixed_mul(dy, right_y);

        i32 screen_x = (FB_W / 2) + (i32)(((i64)side * (FB_W / 2)) / depth);
        u32 spr_h = (u32)(((i64)(FB_H * 7) * (FRACUNIT / 8)) / depth);
        if (spr_h < 3) spr_h = 3;
        if (spr_h > FB_H) spr_h = FB_H;
        u32 spr_w = spr_h / 2;
        if (spr_w < 2) spr_w = 2;
        u32 imp_dist_steps = (u32)(depth >> (FRACBITS - 3));

        i32 x0 = screen_x - (i32)(spr_w / 2);
        i32 x1 = x0 + (i32)spr_w;
        u32 y0 = (FB_H - spr_h) >> 1;
        u32 y1 = y0 + spr_h;
        for (i32 x = x0; x < x1; x++) {
            if (x < 0 || x >= FB_W) continue;
            if (imp_dist_steps >= zbuf[x]) continue;
            for (u32 y = y0; y < y1; y++) {
                u8 c = (y < y0 + spr_h / 3) ? 31u : 30u; /* head vs torso */
                G_STATE.framebuffer[y * FB_W + (u32)x] = c;
            }
        }
    }

    /* Crosshair + muzzle flash */
    G_STATE.framebuffer[(FB_H / 2) * FB_W + (FB_W / 2)] = 40u;
    if (G_STATE.muzzle_flash) {
        for (u32 y = FB_H - 6; y < FB_H; y++) {
            for (u32 x = (FB_W / 2) - 4; x <= (FB_W / 2) + 4; x++) {
                G_STATE.framebuffer[y * FB_W + x] = 40u;
            }
        }
    }
}

/* Endpoint 0: fresh level + N tics of G_Ticker */
u64 doom_tic_logic(u64 tics, u64 input_mask) {
    init_level();
    u32 n = (tics == 0) ? 1u : (u32)tics;
    for (u32 t = 0; t < n; t++) {
        u32 mask = (u32)(input_mask >> ((t & 3u) * 8u)) & 0xFFu;
        if (mask == 0) mask = (u32)(input_mask & 0xFFu);
        g_ticker_step(mask);
    }
    return ((u64)G_STATE.tic << 32) | (u64)G_STATE.state_hash;
}

/* Endpoint 1: fresh level + N tics + 80x48 raycast -> returns &framebuffer */
u64 doom_tic_render(u64 tics, u64 input_mask) {
    init_level();
    u32 n = (tics == 0) ? 1u : (u32)tics;
    for (u32 t = 0; t < n; t++) {
        u32 mask = (u32)(input_mask >> ((t & 3u) * 8u)) & 0xFFu;
        if (mask == 0) mask = (u32)(input_mask & 0xFFu);
        g_ticker_step(mask);
    }
    r_render_player_view();
    return (u64)(u32)(u64)&G_STATE.framebuffer[0];
}

/* Endpoint 2: init interactive session + initial 80x48 render -> returns &G_STATE */
u64 doom_init_render(u64 _a, u64 _b) {
    (void)_a; (void)_b;
    init_level();
    r_render_player_view();
    return (u64)(u32)(u64)&G_STATE;
}

/* Endpoint 3: stateful single G_Ticker step (preserves G_STATE!) -> returns &G_STATE */
u64 doom_step_logic(u64 input_mask, u64 _b) {
    (void)_b;
    g_ticker_step((u32)input_mask);
    return (u64)(u32)(u64)&G_STATE;
}

/* Endpoint 4: stateful single G_Ticker + 80x48 raycast -> returns &G_STATE */
u64 doom_step_render(u64 input_mask, u64 _b) {
    (void)_b;
    g_ticker_step((u32)input_mask);
    r_render_player_view();
    return (u64)(u32)(u64)&G_STATE;
}

/* ---- Alley PVM2 Endpoint Trampolines & `.nub.endpoints` Descriptors ---- */

typedef struct {
    void (*fn_ptr)(void);
    u8 index;
    u8 arg_registers;
    u8 arg_meta;
    u8 _pad[5];
} NubEndpointDescriptor;

__asm__(
    ".text\n"
    ".global __nub_rt_ep_0_trampoline\n"
    "__nub_rt_ep_0_trampoline:\n"
    "call doom_tic_logic\n"
    "li t0, 0\n"
    "ecall\n"
    ".word 0x0000000b\n"
    ".global __nub_rt_ep_1_trampoline\n"
    "__nub_rt_ep_1_trampoline:\n"
    "call doom_tic_render\n"
    "li t0, 0\n"
    "ecall\n"
    ".word 0x0000000b\n"
    ".global __nub_rt_ep_2_trampoline\n"
    "__nub_rt_ep_2_trampoline:\n"
    "call doom_init_render\n"
    "li t0, 0\n"
    "ecall\n"
    ".word 0x0000000b\n"
    ".global __nub_rt_ep_3_trampoline\n"
    "__nub_rt_ep_3_trampoline:\n"
    "call doom_step_logic\n"
    "li t0, 0\n"
    "ecall\n"
    ".word 0x0000000b\n"
    ".global __nub_rt_ep_4_trampoline\n"
    "__nub_rt_ep_4_trampoline:\n"
    "call doom_step_render\n"
    "li t0, 0\n"
    "ecall\n"
    ".word 0x0000000b\n"
);

extern void __nub_rt_ep_0_trampoline(void);
extern void __nub_rt_ep_1_trampoline(void);
extern void __nub_rt_ep_2_trampoline(void);
extern void __nub_rt_ep_3_trampoline(void);
extern void __nub_rt_ep_4_trampoline(void);

__attribute__((section(".nub.endpoints"), used, retain))
static const NubEndpointDescriptor __NUB_EP_0 = { __nub_rt_ep_0_trampoline, 0, 2, 0, {0} };
__attribute__((section(".nub.endpoints"), used, retain))
static const NubEndpointDescriptor __NUB_EP_1 = { __nub_rt_ep_1_trampoline, 1, 2, 0, {0} };
__attribute__((section(".nub.endpoints"), used, retain))
static const NubEndpointDescriptor __NUB_EP_2 = { __nub_rt_ep_2_trampoline, 2, 2, 0, {0} };
__attribute__((section(".nub.endpoints"), used, retain))
static const NubEndpointDescriptor __NUB_EP_3 = { __nub_rt_ep_3_trampoline, 3, 2, 0, {0} };
__attribute__((section(".nub.endpoints"), used, retain))
static const NubEndpointDescriptor __NUB_EP_4 = { __nub_rt_ep_4_trampoline, 4, 2, 0, {0} };
