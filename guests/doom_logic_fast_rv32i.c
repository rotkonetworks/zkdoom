/*
 * Fast batched freestanding pure-RV32I DOOM game-logic guest (for full-step proving inside ligerito-vm).
 * Derived from guests/doom_logic_rv32i.c: 16.16-style fixed-point E1M1 movement, wall-sliding collision,
 * 4 patrolling Imps, hitscan pistol, and deterministic FNV-1a state checksum.
 *
 * Optimizations over doom_logic_rv32i.c (100% semantically identical state & hash for all num_tics >= 1):
 *   1. FNV-1a state_hash runs once at the end of doom_step_logic(input_mask, num_tics) instead of every tic.
 *   2. Register-hoists tic, px, py, angle, ammo, kills, muzzle_flash across the batch loop and commits once.
 *   3. Hoists loop-invariant input decoding (turn delta, forward/back speed, strafe/fire flags) out of the loop.
 *
 * ABI (linked via doom_logic_rv32i.ld):
 *   a0 = input_mask (BTN_FWD|BTN_BACK|BTN_LEFT|BTN_RIGHT|BTN_FIRE|BTN_STRAFE_L|BTN_STRAFE_R)
 *   a1 = num_tics (0 treated as 1)
 *   Returns state_hash in a0, leaves updated DoomLogicState in RAM at 0x0010_0204, and halts via ECALL.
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
    if ((u32)mx >= MAP_W || (u32)my >= MAP_H) return 1;
    return E1M1_MAP[my][mx];
}

static inline u32 mix_hash(u32 h, u32 v) {
    /* FNV-1a step using native RV32IM hardware MUL. */
    return (h ^ v) * 16777619u;
}

u32 doom_step_logic(u32 input_mask, u32 num_tics) {
    if (num_tics == 0u) num_tics = 1u;

    /* Register-hoist hot player state across the entire batch. */
    u32 tic   = G_STATE.tic;
    i32 px    = G_STATE.px;
    i32 py    = G_STATE.py;
    u32 angle = G_STATE.angle;
    i32 ammo  = G_STATE.ammo;
    u32 kills = G_STATE.kills;
    u32 muzzle_flash = 0u;

    /* Hoist loop-invariant input decoding. */
    u32 turn = 0u;
    if (input_mask & BTN_LEFT)  turn = (turn - 5u) & 255u;
    if (input_mask & BTN_RIGHT) turn = (turn + 5u) & 255u;

    i32 speed = 0;
    if (input_mask & BTN_FWD)  speed += 750;
    if (input_mask & BTN_BACK) speed -= 562;

    u32 do_strafe_l = input_mask & BTN_STRAFE_L;
    u32 do_strafe_r = input_mask & BTN_STRAFE_R;
    u32 do_fire     = input_mask & BTN_FIRE;

    for (u32 step = 0u; step < num_tics; step++) {
        tic += 1u;
        muzzle_flash = 0u;

        if (turn != 0u) {
            angle = (angle + turn) & 255u;
        }

        i32 dx = 0;
        i32 dy = 0;
        if (speed != 0) {
            dx = mul_q12(doom_cos(angle), speed);
            dy = mul_q12(doom_sin(angle), speed);
        }
        if (do_strafe_l) {
            dx += mul_q12(doom_cos((angle - 64u) & 255u), 562);
            dy += mul_q12(doom_sin((angle - 64u) & 255u), 562);
        }
        if (do_strafe_r) {
            dx += mul_q12(doom_cos((angle + 64u) & 255u), 562);
            dy += mul_q12(doom_sin((angle + 64u) & 255u), 562);
        }

        if (dx != 0) {
            i32 nx = px + dx;
            if (map_at(nx, py) == 0) px = nx;
        }
        if (dy != 0) {
            i32 ny = py + dy;
            if (map_at(px, ny) == 0) py = ny;
        }

        for (u32 i = 0; i < NUM_IMPS; i++) {
            Mobj *m = &G_STATE.imps[i];
            if (!m->alive) continue;
            i32 mx = m->x + m->vx;
            i32 my = m->y + m->vy;
            if (map_at(mx, m->y) == 0) m->x = mx; else m->vx = -m->vx;
            if (map_at(m->x, my) == 0) m->y = my; else m->vy = -m->vy;
        }

        if (do_fire && ammo > 0) {
            ammo -= 1;
            muzzle_flash = 1u;
            i32 rdx = doom_cos(angle) >> 3;
            i32 rdy = doom_sin(angle) >> 3;
            i32 rx = px;
            i32 ry = py;
            for (u32 ray = 0; ray < 32; ray++) {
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
                            kills += 1u;
                        }
                        ray = 32;
                        break;
                    }
                }
            }
        }
    }

    /* Commit final hoisted state back to RAM once per batch. */
    G_STATE.tic          = tic;
    G_STATE.px           = px;
    G_STATE.py           = py;
    G_STATE.angle        = angle;
    G_STATE.ammo         = ammo;
    G_STATE.kills        = kills;
    G_STATE.muzzle_flash = muzzle_flash;

    /* Compute deterministic 18-step FNV-1a state_hash once at batch end. */
    u32 h = 0x811c9dc5u;
    h = mix_hash(h, tic);
    h = mix_hash(h, (u32)px);
    h = mix_hash(h, (u32)py);
    h = mix_hash(h, angle);
    h = mix_hash(h, (u32)ammo);
    h = mix_hash(h, kills);
    for (u32 i = 0; i < NUM_IMPS; i++) {
        h = mix_hash(h, (u32)G_STATE.imps[i].x);
        h = mix_hash(h, (u32)G_STATE.imps[i].y);
        h = mix_hash(h, G_STATE.imps[i].alive);
    }
    G_STATE.state_hash = h;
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
