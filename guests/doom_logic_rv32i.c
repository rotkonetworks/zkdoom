/*
 * Freestanding pure-RV32I DOOM game-logic guest (for full-step proving inside ligerito-vm).
 * Derived from guests/doom_tic.c: 16.16-style fixed-point E1M1 movement, wall-sliding collision,
 * 4 patrolling Imps, hitscan pistol, and deterministic FNV-1a state checksum.
 *
 * Uses pure 32-bit math (zero i64 multiplies/divisions, zero software libcalls) so each tic
 * executes in a few hundred RV32I instructions and proves end-to-end inside ligerito-vm
 * (including browser WASM).
 *
 * ABI (linked via doom_logic_rv32i.ld):
 *   a0 = input_mask (BTN_FWD|BTN_BACK|BTN_LEFT|BTN_RIGHT|BTN_FIRE|BTN_STRAFE_L|BTN_STRAFE_R)
 *   Returns state_hash in a0, leaves updated DoomLogicState in RAM, and halts via ECALL.
 */
typedef unsigned char u8;
typedef unsigned int  u32;
typedef int           i32;

#define FRACBITS 12
#define FRACUNIT (1 << FRACBITS)

/* Q12 sine table (0..64 = 0..pi/2, values in 0..4096) */
static const i32 SIN_Q12[65] = {
       0,  100,  201,  301,  401,  501,  601,  700,
     799,  897,  995, 1092, 1189, 1285, 1380, 1474,
    1567, 1660, 1751, 1842, 1931, 2019, 2106, 2191,
    2276, 2359, 2440, 2520, 2598, 2675, 2751, 2824,
    2896, 2967, 3035, 3102, 3166, 3229, 3290, 3349,
    3406, 3461, 3513, 3564, 3612, 3659, 3703, 3745,
    3784, 3822, 3857, 3889, 3920, 3948, 3973, 3996,
    4017, 4036, 4052, 4065, 4076, 4085, 4091, 4095,
    4096
};

/* Pure RV32IM 32-bit multiply (1 hardware MUL instruction, proved over Z by ligerito-bitz). */
static inline i32 mul_q12(i32 trig, i32 mag) {
    /* |trig| <= 4096, |mag| <= 750 => |trig * mag| <= 3,072,000 << 2^31. */
    return (trig * mag) >> FRACBITS;
}

static inline i32 doom_sin(u32 ang) {
    ang &= 255u;
    if (ang <= 64u)  return  SIN_Q12[ang];
    if (ang <= 128u) return  SIN_Q12[128u - ang];
    if (ang <= 192u) return -SIN_Q12[ang - 128u];
    return -SIN_Q12[256u - ang];
}

static inline i32 doom_cos(u32 ang) {
    return doom_sin(ang + 64u);
}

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

#define BTN_FWD      (1u << 0)
#define BTN_BACK     (1u << 1)
#define BTN_LEFT     (1u << 2)
#define BTN_RIGHT    (1u << 3)
#define BTN_FIRE     (1u << 4)
#define BTN_STRAFE_L (1u << 5)
#define BTN_STRAFE_R (1u << 6)

#define NUM_IMPS 4

typedef struct {
    i32 x, y;
    i32 vx, vy;
    i32 hp;
    u32 alive;
} Mobj;

typedef struct {
    u32 tic;
    i32 px, py;
    u32 angle;
    i32 health;
    i32 ammo;
    u32 kills;
    u32 state_hash;
    u32 muzzle_flash;
    Mobj imps[NUM_IMPS];
} DoomLogicState;

/* Pre-initialized E1M1 starting state (zero-cost boot inside zkVM). */
DoomLogicState G_STATE = {
    .tic = 0,
    .px = (2 * FRACUNIT) + (FRACUNIT / 2),
    .py = (13 * FRACUNIT) + (FRACUNIT / 2),
    .angle = 224u,
    .health = 100,
    .ammo = 50,
    .kills = 0,
    .state_hash = 0,
    .muzzle_flash = 0,
    .imps = {
        { 5 * FRACUNIT,  9 * FRACUNIT,  75, -50, 60, 1 },
        { 9 * FRACUNIT,  7 * FRACUNIT, -62,  56, 60, 1 },
        {11 * FRACUNIT,  4 * FRACUNIT,  44,  69, 60, 1 },
        { 4 * FRACUNIT,  3 * FRACUNIT,  69,  38, 60, 1 },
    },
};

static inline u8 map_at(i32 fx, i32 fy) {
    i32 mx = fx >> FRACBITS;
    i32 my = fy >> FRACBITS;
    if (mx < 0 || mx >= MAP_W || my < 0 || my >= MAP_H) return 1;
    return E1M1_MAP[my][mx];
}

static inline u32 mix_hash(u32 h, u32 v) {
    /* FNV-1a step using native RV32IM hardware MUL. */
    return (h ^ v) * 16777619u;
}

static u32 doom_step_one(u32 input_mask) {
    G_STATE.tic += 1u;
    G_STATE.muzzle_flash = 0u;

    if (input_mask & BTN_LEFT)  G_STATE.angle = (G_STATE.angle - 5u) & 255u;
    if (input_mask & BTN_RIGHT) G_STATE.angle = (G_STATE.angle + 5u) & 255u;

    i32 speed = 0;
    if (input_mask & BTN_FWD)  speed += 750;
    if (input_mask & BTN_BACK) speed -= 562;

    i32 dx = 0;
    i32 dy = 0;
    if (speed != 0) {
        dx = mul_q12(doom_cos(G_STATE.angle), speed);
        dy = mul_q12(doom_sin(G_STATE.angle), speed);
    }
    if (input_mask & BTN_STRAFE_L) {
        dx += mul_q12(doom_cos((G_STATE.angle - 64u) & 255u), 562);
        dy += mul_q12(doom_sin((G_STATE.angle - 64u) & 255u), 562);
    }
    if (input_mask & BTN_STRAFE_R) {
        dx += mul_q12(doom_cos((G_STATE.angle + 64u) & 255u), 562);
        dy += mul_q12(doom_sin((G_STATE.angle + 64u) & 255u), 562);
    }

    i32 nx = G_STATE.px + dx;
    i32 ny = G_STATE.py + dy;
    if (map_at(nx, G_STATE.py) == 0) G_STATE.px = nx;
    if (map_at(G_STATE.px, ny) == 0) G_STATE.py = ny;

    for (u32 i = 0; i < NUM_IMPS; i++) {
        Mobj *m = &G_STATE.imps[i];
        if (!m->alive) continue;
        i32 mx = m->x + m->vx;
        i32 my = m->y + m->vy;
        if (map_at(mx, m->y) == 0) m->x = mx; else m->vx = -m->vx;
        if (map_at(m->x, my) == 0) m->y = my; else m->vy = -m->vy;
    }

    if ((input_mask & BTN_FIRE) && G_STATE.ammo > 0) {
        G_STATE.ammo -= 1;
        G_STATE.muzzle_flash = 1u;
        i32 rdx = doom_cos(G_STATE.angle) >> 3;
        i32 rdy = doom_sin(G_STATE.angle) >> 3;
        i32 rx = G_STATE.px;
        i32 ry = G_STATE.py;
        for (u32 step = 0; step < 32; step++) {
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
                        m->alive = 0u;
                        G_STATE.kills += 1u;
                    }
                    step = 32;
                    break;
                }
            }
        }
    }

    u32 h = 0x811c9dc5u;
    h = mix_hash(h, G_STATE.tic);
    h = mix_hash(h, (u32)G_STATE.px);
    h = mix_hash(h, (u32)G_STATE.py);
    h = mix_hash(h, G_STATE.angle);
    h = mix_hash(h, (u32)G_STATE.ammo);
    h = mix_hash(h, G_STATE.kills);
    for (u32 i = 0; i < NUM_IMPS; i++) {
        h = mix_hash(h, (u32)G_STATE.imps[i].x);
        h = mix_hash(h, (u32)G_STATE.imps[i].y);
        h = mix_hash(h, G_STATE.imps[i].alive);
    }
    G_STATE.state_hash = h;
    return h;
}

u32 doom_step_logic(u32 input_mask, u32 num_tics) {
    if (num_tics == 0u) num_tics = 1u;
    u32 h = 0u;
    for (u32 step = 0u; step < num_tics; step++) {
        h = doom_step_one(input_mask);
    }
    return h;
}

__asm__(
    ".section .text.entry,\"ax\",@progbits\n"
    ".globl _start\n"
    ".balign 4\n"
    "_start:\n"
    "  call doom_step_logic\n"
    "  ecall\n"
);
