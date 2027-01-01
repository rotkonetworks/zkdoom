/* tslint:disable */
/* eslint-disable */

/**
 * Real 1993 DOOM (`doomgeneric` + `doom1.wad`) executing pure RV32IM on `ligerito_vm::FastMachine`.
 */
export class LigeritoVmDoom {
    free(): void;
    [Symbol.dispose](): void;
    console_tail(): string;
    constructor(elf_bytes: Uint8Array, wad_bytes: Uint8Array);
    rgba_bytes(): Uint8Array;
    tick(keymask: number): TickStats;
    tick_with_gas_limit(keymask: number, gas_limit: number): TickStats;
    code_instrs: number;
    height: number;
    init_alu_gas: number;
    init_branch_gas: number;
    init_cycles: number;
    init_gas: number;
    init_ms: number;
    init_muldiv_gas: number;
    init_ram_gas: number;
    peak_tic_gas: number;
    total_cycles: number;
    total_gas: number;
    total_tics: number;
    width: number;
}

/**
 * Stateful RV32I DOOM game-logic prover backed directly by `ligerito_vm::prove_vm` + `verify_vm`.
 */
export class LigeritoVmLogicProver {
    free(): void;
    [Symbol.dispose](): void;
    constructor(logic_elf_bytes: Uint8Array);
    step_and_prove(input_mask: number, hvzk: boolean, experimental: boolean): LogicProofStats;
    step_and_prove_batch(input_mask: number, num_tics: number, experimental: boolean, log_inv_rate: number): LogicProofStats;
}

/**
 * Statistics returned by a real full-step `ligerito-vm` proof over `doom_logic_rv32i.elf`.
 */
export class LogicProofStats {
    private constructor();
    free(): void;
    [Symbol.dispose](): void;
    ammo: number;
    angle: number;
    cycles: number;
    gas_used: number;
    kills: number;
    log1: number;
    log2: number;
    log_inv_rate: number;
    num_cycles_padded: number;
    num_instrs: number;
    ok: boolean;
    proof_bytes: number;
    prove_ms: number;
    px: number;
    py: number;
    state_hash: number;
    tics_proved: number;
    verify_ms: number;
}

/**
 * Statistics returned from a single real 1993 DOOM tic on `ligerito-vm`.
 */
export class TickStats {
    private constructor();
    free(): void;
    [Symbol.dispose](): void;
    alu_gas: number;
    branch_gas: number;
    cycles: number;
    frame_hash: number;
    gas: number;
    ms: number;
    muldiv_gas: number;
    out_of_gas: boolean;
    ram_gas: number;
}

export function initThreadPool(num_threads: number): Promise<any>;

export class wbg_rayon_PoolBuilder {
    private constructor();
    free(): void;
    [Symbol.dispose](): void;
    build(): void;
    mainJS(): string;
    numThreads(): number;
    receiver(): number;
}

export function wbg_rayon_start_worker(receiver: number): void;

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly __wbg_get_ligeritovmdoom_code_instrs: (a: number) => number;
    readonly __wbg_get_ligeritovmdoom_height: (a: number) => number;
    readonly __wbg_get_ligeritovmdoom_init_alu_gas: (a: number) => number;
    readonly __wbg_get_ligeritovmdoom_init_branch_gas: (a: number) => number;
    readonly __wbg_get_ligeritovmdoom_init_cycles: (a: number) => number;
    readonly __wbg_get_ligeritovmdoom_init_gas: (a: number) => number;
    readonly __wbg_get_ligeritovmdoom_init_ms: (a: number) => number;
    readonly __wbg_get_ligeritovmdoom_init_muldiv_gas: (a: number) => number;
    readonly __wbg_get_ligeritovmdoom_init_ram_gas: (a: number) => number;
    readonly __wbg_get_ligeritovmdoom_peak_tic_gas: (a: number) => number;
    readonly __wbg_get_ligeritovmdoom_total_cycles: (a: number) => number;
    readonly __wbg_get_ligeritovmdoom_total_gas: (a: number) => number;
    readonly __wbg_get_ligeritovmdoom_total_tics: (a: number) => number;
    readonly __wbg_get_ligeritovmdoom_width: (a: number) => number;
    readonly __wbg_get_logicproofstats_ammo: (a: number) => number;
    readonly __wbg_get_logicproofstats_angle: (a: number) => number;
    readonly __wbg_get_logicproofstats_cycles: (a: number) => number;
    readonly __wbg_get_logicproofstats_gas_used: (a: number) => number;
    readonly __wbg_get_logicproofstats_kills: (a: number) => number;
    readonly __wbg_get_logicproofstats_log1: (a: number) => number;
    readonly __wbg_get_logicproofstats_log2: (a: number) => number;
    readonly __wbg_get_logicproofstats_log_inv_rate: (a: number) => number;
    readonly __wbg_get_logicproofstats_num_cycles_padded: (a: number) => number;
    readonly __wbg_get_logicproofstats_num_instrs: (a: number) => number;
    readonly __wbg_get_logicproofstats_ok: (a: number) => number;
    readonly __wbg_get_logicproofstats_proof_bytes: (a: number) => number;
    readonly __wbg_get_logicproofstats_prove_ms: (a: number) => number;
    readonly __wbg_get_logicproofstats_px: (a: number) => number;
    readonly __wbg_get_logicproofstats_py: (a: number) => number;
    readonly __wbg_get_logicproofstats_state_hash: (a: number) => number;
    readonly __wbg_get_logicproofstats_tics_proved: (a: number) => number;
    readonly __wbg_get_logicproofstats_verify_ms: (a: number) => number;
    readonly __wbg_get_tickstats_alu_gas: (a: number) => number;
    readonly __wbg_get_tickstats_branch_gas: (a: number) => number;
    readonly __wbg_get_tickstats_cycles: (a: number) => number;
    readonly __wbg_get_tickstats_frame_hash: (a: number) => number;
    readonly __wbg_get_tickstats_gas: (a: number) => number;
    readonly __wbg_get_tickstats_ms: (a: number) => number;
    readonly __wbg_get_tickstats_muldiv_gas: (a: number) => number;
    readonly __wbg_get_tickstats_out_of_gas: (a: number) => number;
    readonly __wbg_get_tickstats_ram_gas: (a: number) => number;
    readonly __wbg_ligeritovmdoom_free: (a: number, b: number) => void;
    readonly __wbg_ligeritovmlogicprover_free: (a: number, b: number) => void;
    readonly __wbg_logicproofstats_free: (a: number, b: number) => void;
    readonly __wbg_set_ligeritovmdoom_code_instrs: (a: number, b: number) => void;
    readonly __wbg_set_ligeritovmdoom_height: (a: number, b: number) => void;
    readonly __wbg_set_ligeritovmdoom_init_alu_gas: (a: number, b: number) => void;
    readonly __wbg_set_ligeritovmdoom_init_branch_gas: (a: number, b: number) => void;
    readonly __wbg_set_ligeritovmdoom_init_cycles: (a: number, b: number) => void;
    readonly __wbg_set_ligeritovmdoom_init_gas: (a: number, b: number) => void;
    readonly __wbg_set_ligeritovmdoom_init_ms: (a: number, b: number) => void;
    readonly __wbg_set_ligeritovmdoom_init_muldiv_gas: (a: number, b: number) => void;
    readonly __wbg_set_ligeritovmdoom_init_ram_gas: (a: number, b: number) => void;
    readonly __wbg_set_ligeritovmdoom_peak_tic_gas: (a: number, b: number) => void;
    readonly __wbg_set_ligeritovmdoom_total_cycles: (a: number, b: number) => void;
    readonly __wbg_set_ligeritovmdoom_total_gas: (a: number, b: number) => void;
    readonly __wbg_set_ligeritovmdoom_total_tics: (a: number, b: number) => void;
    readonly __wbg_set_ligeritovmdoom_width: (a: number, b: number) => void;
    readonly __wbg_set_logicproofstats_ammo: (a: number, b: number) => void;
    readonly __wbg_set_logicproofstats_angle: (a: number, b: number) => void;
    readonly __wbg_set_logicproofstats_cycles: (a: number, b: number) => void;
    readonly __wbg_set_logicproofstats_gas_used: (a: number, b: number) => void;
    readonly __wbg_set_logicproofstats_kills: (a: number, b: number) => void;
    readonly __wbg_set_logicproofstats_log1: (a: number, b: number) => void;
    readonly __wbg_set_logicproofstats_log2: (a: number, b: number) => void;
    readonly __wbg_set_logicproofstats_log_inv_rate: (a: number, b: number) => void;
    readonly __wbg_set_logicproofstats_num_cycles_padded: (a: number, b: number) => void;
    readonly __wbg_set_logicproofstats_num_instrs: (a: number, b: number) => void;
    readonly __wbg_set_logicproofstats_ok: (a: number, b: number) => void;
    readonly __wbg_set_logicproofstats_proof_bytes: (a: number, b: number) => void;
    readonly __wbg_set_logicproofstats_prove_ms: (a: number, b: number) => void;
    readonly __wbg_set_logicproofstats_px: (a: number, b: number) => void;
    readonly __wbg_set_logicproofstats_py: (a: number, b: number) => void;
    readonly __wbg_set_logicproofstats_state_hash: (a: number, b: number) => void;
    readonly __wbg_set_logicproofstats_tics_proved: (a: number, b: number) => void;
    readonly __wbg_set_logicproofstats_verify_ms: (a: number, b: number) => void;
    readonly __wbg_set_tickstats_alu_gas: (a: number, b: number) => void;
    readonly __wbg_set_tickstats_branch_gas: (a: number, b: number) => void;
    readonly __wbg_set_tickstats_cycles: (a: number, b: number) => void;
    readonly __wbg_set_tickstats_frame_hash: (a: number, b: number) => void;
    readonly __wbg_set_tickstats_gas: (a: number, b: number) => void;
    readonly __wbg_set_tickstats_ms: (a: number, b: number) => void;
    readonly __wbg_set_tickstats_muldiv_gas: (a: number, b: number) => void;
    readonly __wbg_set_tickstats_out_of_gas: (a: number, b: number) => void;
    readonly __wbg_set_tickstats_ram_gas: (a: number, b: number) => void;
    readonly __wbg_tickstats_free: (a: number, b: number) => void;
    readonly __wbg_wbg_rayon_poolbuilder_free: (a: number, b: number) => void;
    readonly initThreadPool: (a: number) => any;
    readonly ligeritovmdoom_console_tail: (a: number) => [number, number];
    readonly ligeritovmdoom_new: (a: number, b: number, c: number, d: number) => [number, number, number];
    readonly ligeritovmdoom_rgba_bytes: (a: number) => [number, number];
    readonly ligeritovmdoom_tick: (a: number, b: number) => [number, number, number];
    readonly ligeritovmdoom_tick_with_gas_limit: (a: number, b: number, c: number) => [number, number, number];
    readonly ligeritovmlogicprover_new: (a: number, b: number) => [number, number, number];
    readonly ligeritovmlogicprover_step_and_prove: (a: number, b: number, c: number, d: number) => [number, number, number];
    readonly ligeritovmlogicprover_step_and_prove_batch: (a: number, b: number, c: number, d: number, e: number) => [number, number, number];
    readonly wbg_rayon_poolbuilder_build: (a: number) => void;
    readonly wbg_rayon_poolbuilder_mainJS: (a: number) => any;
    readonly wbg_rayon_poolbuilder_numThreads: (a: number) => number;
    readonly wbg_rayon_poolbuilder_receiver: (a: number) => number;
    readonly wbg_rayon_start_worker: (a: number) => void;
    readonly memory: WebAssembly.Memory;
    readonly __externref_table_alloc: () => number;
    readonly __wbindgen_externrefs: WebAssembly.Table;
    readonly __wbindgen_free: (a: number, b: number, c: number) => void;
    readonly __wbindgen_malloc: (a: number, b: number) => number;
    readonly __externref_table_dealloc: (a: number) => void;
    readonly __wbindgen_thread_destroy: (a?: number, b?: number, c?: number) => void;
    readonly __wbindgen_start: (a: number) => void;
}

export type SyncInitInput = BufferSource | WebAssembly.Module;

/**
 * Instantiates the given `module`, which can either be bytes or
 * a precompiled `WebAssembly.Module`.
 *
 * @param {{ module: SyncInitInput, memory?: WebAssembly.Memory, thread_stack_size?: number }} module - Passing `SyncInitInput` directly is deprecated.
 * @param {WebAssembly.Memory} memory - Deprecated.
 *
 * @returns {InitOutput}
 */
export function initSync(module: { module: SyncInitInput, memory?: WebAssembly.Memory, thread_stack_size?: number } | SyncInitInput, memory?: WebAssembly.Memory): InitOutput;

/**
 * If `module_or_path` is {RequestInfo} or {URL}, makes a request and
 * for everything else, calls `WebAssembly.instantiate` directly.
 *
 * @param {{ module_or_path: InitInput | Promise<InitInput>, memory?: WebAssembly.Memory, thread_stack_size?: number }} module_or_path - Passing `InitInput` directly is deprecated.
 * @param {WebAssembly.Memory} memory - Deprecated.
 *
 * @returns {Promise<InitOutput>}
 */
export default function __wbg_init (module_or_path?: { module_or_path: InitInput | Promise<InitInput>, memory?: WebAssembly.Memory, thread_stack_size?: number } | InitInput | Promise<InitInput>, memory?: WebAssembly.Memory): Promise<InitOutput>;
