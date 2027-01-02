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
    /**
     * Current value of the fast GPU GKR prover flag.
     */
    fast_gpu_gkr(): boolean;
    /**
     * Try to bring up a resident WebGPU BitZ prover (shared `wgpu::Device` +
     * `WebGpuProver` + `WebGpuGkrProver`). Returns `true` on success and keeps
     * `self` on the CPU path otherwise; proving never fails just because the
     * GPU adapter is unavailable.
     */
    init_webgpu(): Promise<boolean>;
    constructor(logic_elf_bytes: Uint8Array);
    /**
     * Toggle the fast GPU GKR prover flag live on the resident WebGPU prover.
     */
    set_fast_gpu_gkr(enabled: boolean): void;
    step_and_prove(input_mask: number, hvzk: boolean, experimental: boolean): LogicProofStats;
    step_and_prove_batch(input_mask: number, num_tics: number, experimental: boolean, log_inv_rate: number): LogicProofStats;
    /**
     * Async proving path: uses the resident WebGPU prover when bound and
     * falls back to the synchronous CPU prover otherwise (same prepare /
     * verify / commit pipeline as the sync path).
     */
    step_and_prove_batch_async(input_mask: number, num_tics: number, experimental: boolean, log_inv_rate: number): Promise<LogicProofStats>;
    /**
     * Async pipelined prove-only path: proves the batch (WebGPU when bound, else CPU),
     * optimistically commits `self.ram` so batch `N+1` can begin immediately, and returns
     * all `LogicProofStats` fields plus `verified: false` and `proof_payload: Uint8Array`
     * for parallel verification in [`LigeritoVmLogicVerifier::verify_payload`].
     */
    step_and_prove_only_batch_async(input_mask: number, num_tics: number, experimental: boolean, log_inv_rate: number): Promise<any>;
    /**
     * `"webgpu"` when a resident GPU prover is bound, else `"cpu"`.
     */
    webgpu_adapter(): string;
    /**
     * Human-readable WebGPU adapter name and device type (e.g. `"AMD ... (DiscreteGpu)"`).
     */
    webgpu_adapter_name(): string | undefined;
    /**
     * Last error returned by `init_webgpu()`, if initialization failed.
     */
    webgpu_error(): string | undefined;
}

/**
 * Standalone verifier for pipelined proof verification inside a dedicated Web Worker.
 */
export class LigeritoVmLogicVerifier {
    free(): void;
    [Symbol.dispose](): void;
    /**
     * Decode a serialized [`ProofPayload`] and return live cryptographic metadata
     * (Merkle commitment roots, policy, PC, state hash, gas, ammo RAM, proof counts).
     */
    inspect_payload(payload: Uint8Array): string;
    constructor(logic_elf: Uint8Array);
    /**
     * Flip a single bit across 8 independent cryptographic fields of an honest proof
     * and confirm every mutation fails cryptographic verification (`verify_vm_bitz:`).
     */
    run_bitflip_audit(honest_payload: Uint8Array): string;
    /**
     * Run a live adversarial faulty-frame soundness audit on an honest serialized payload.
     * Confirms the honest payload verifies, then tampers 6 independent fields and confirms
     * every forged frame is cryptographically rejected (`verify_vm_bitz:`).
     */
    run_faulty_frame_audit(honest_payload: Uint8Array): string;
    /**
     * Instantiate a fresh local prover and confirm it refuses to produce proofs
     * for 3 unsatisfiable forged statements (state_hash, ammo_ram, gas).
     */
    run_forged_prove_audit(logic_elf: Uint8Array): string;
    /**
     * Cross-swap proofs between two distinct verified batches and confirm both
     * substitutions fail cryptographic verification (`verify_vm_bitz:`).
     */
    run_replay_audit(payload_a: Uint8Array, payload_b: Uint8Array): string;
    /**
     * Confirm an honest proof verifies for `self` yet fails cryptographically
     * against a verifier instantiated for a different guest ELF binary.
     */
    run_wrong_guest_audit(honest_payload: Uint8Array, other_elf: Uint8Array): string;
    verify_payload(payload: Uint8Array): VerifyPayloadResult;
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

/**
 * Result returned by [`LigeritoVmLogicVerifier::verify_payload`].
 */
export class VerifyPayloadResult {
    private constructor();
    free(): void;
    [Symbol.dispose](): void;
    ok: boolean;
    state_hash: number;
    verify_ms: number;
}

/**
 * Persistent browser WebGPU Ligerito prover sharing one `GPUDevice` and compiled WGSL pipelines.
 */
export class WebGpuLigeritoProver {
    private constructor();
    free(): void;
    [Symbol.dispose](): void;
    /**
     * Active WebGPU adapter name.
     */
    adapter_name(): string;
    /**
     * Active wgpu backend name (e.g. `"BrowserWebGpu"`).
     */
    backend(): string;
    /**
     * Request a high-performance WebGPU adapter and compile Ligerito's WGSL compute pipelines.
     */
    static create(): Promise<WebGpuLigeritoProver>;
    /**
     * Probed `max_buffer_size` in bytes.
     */
    max_buffer_size(): bigint;
    /**
     * Probed `max_storage_buffer_binding_size` in bytes.
     */
    max_storage_buffer_binding_size(): number;
    /**
     * Prove a `BinaryElem32` polynomial on WebGPU and return bincode-serialized proof bytes
     * (async GPU drop-in for `prove()`).
     */
    prove(polynomial: Uint32Array, config_size: number, transcript?: string | null): Promise<Uint8Array>;
    /**
     * Prove a `BinaryElem32` polynomial on WebGPU and return `postcard`-serialized proof bytes.
     */
    prove_postcard(polynomial: Uint32Array, config_size: number, transcript?: string | null): Promise<Uint8Array>;
    /**
     * Prove a `BinaryElem32` polynomial with explicit evaluation claims on WebGPU and return
     * `postcard`-serialized `FinalizedLigeritoProof` bytes.
     */
    prove_with_evaluations_postcard(polynomial: Uint32Array, eval_indices: Uint32Array, config_size: number, stmt_label: string, stmt: Uint8Array, transcript?: string | null): Promise<Uint8Array>;
    /**
     * Prove an HVZK `ZkLayout` commitment with public evaluation claims on WebGPU and return
     * `postcard`-serialized `FinalizedLigeritoProof` bytes (matching `zkdoom` HVZK schemes).
     */
    prove_zk_postcard(public_words: Uint32Array, private_witness: Uint32Array, config_size: number, public_rows: number, stmt_label: string, stmt: Uint8Array, transcript?: string | null): Promise<Uint8Array>;
}

/**
 * Generate random polynomial and prove it entirely within WASM
 *
 * This avoids copying large polynomials from JS to WASM, which is crucial
 * for large sizes like 2^28 (1GB of data).
 *
 * # Arguments
 * * `config_size` - Log2 of polynomial size (12, 16, 20, 24, 28, 30)
 * * `seed` - Random seed for reproducibility
 * * `transcript` - Optional transcript type: "blake3" (default), "sha256", "merlin", or "blake2b"
 *
 * # Returns
 * Serialized proof bytes
 */
export function generate_and_prove(config_size: number, seed: bigint, transcript?: string | null): Uint8Array;

/**
 * Get the expected polynomial size for a given config
 *
 * # Example (JavaScript)
 * ```javascript
 * const size = get_polynomial_size(12); // Returns 4096 (2^12)
 * ```
 */
export function get_polynomial_size(config_size: number): number;

/**
 * Initialize the WASM module (sets up panic hook for better error messages)
 */
export function init(): void;

export function initThreadPool(num_threads: number): Promise<any>;

/**
 * Check whether a WebGPU adapter is available in the current browser context.
 */
export function is_webgpu_available(): Promise<boolean>;

/**
 * Generate a Ligerito proof from a polynomial
 *
 * # Arguments
 * * `polynomial` - Polynomial coefficients as u32 array
 * * `config_size` - Log2 of polynomial size (12, 20, or 24)
 * * `transcript` - Optional transcript type: "blake3" (default), "sha256", "merlin", or "blake2b"
 *
 * # Returns
 * Serialized proof bytes
 *
 * # Example (JavaScript)
 * ```javascript
 * const polynomial = new Uint32Array(4096); // 2^12
 * // Fill with data...
 * const proof = prove(polynomial, 12, "blake3");
 * ```
 */
export function prove(polynomial: Uint32Array, config_size: number, transcript?: string | null): Uint8Array;

/**
 * Verify a Ligerito proof
 *
 * # Arguments
 * * `proof_bytes` - Serialized proof bytes (from `prove()`)
 * * `config_size` - Log2 of polynomial size (12, 20, or 24)
 * * `transcript` - Optional transcript type: "blake3" (default), "sha256", "merlin", or "blake2b"
 *   Must match the transcript used when generating the proof!
 *
 * # Returns
 * true if proof is valid, false otherwise
 *
 * # Example (JavaScript)
 * ```javascript
 * const isValid = verify(proofBytes, 12, "blake3");
 * console.log('Valid:', isValid);
 * ```
 */
export function verify(proof_bytes: Uint8Array, config_size: number, transcript?: string | null): boolean;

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
    readonly __wbg_get_verifypayloadresult_ok: (a: number) => number;
    readonly __wbg_get_verifypayloadresult_state_hash: (a: number) => number;
    readonly __wbg_get_verifypayloadresult_verify_ms: (a: number) => number;
    readonly __wbg_ligeritovmdoom_free: (a: number, b: number) => void;
    readonly __wbg_ligeritovmlogicprover_free: (a: number, b: number) => void;
    readonly __wbg_ligeritovmlogicverifier_free: (a: number, b: number) => void;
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
    readonly __wbg_set_verifypayloadresult_ok: (a: number, b: number) => void;
    readonly __wbg_set_verifypayloadresult_state_hash: (a: number, b: number) => void;
    readonly __wbg_set_verifypayloadresult_verify_ms: (a: number, b: number) => void;
    readonly __wbg_tickstats_free: (a: number, b: number) => void;
    readonly __wbg_verifypayloadresult_free: (a: number, b: number) => void;
    readonly __wbg_wbg_rayon_poolbuilder_free: (a: number, b: number) => void;
    readonly __wbg_webgpuligeritoprover_free: (a: number, b: number) => void;
    readonly generate_and_prove: (a: number, b: bigint, c: number, d: number) => [number, number, number, number];
    readonly get_polynomial_size: (a: number) => [number, number, number];
    readonly init: () => void;
    readonly initThreadPool: (a: number) => any;
    readonly is_webgpu_available: () => any;
    readonly ligeritovmdoom_console_tail: (a: number) => [number, number];
    readonly ligeritovmdoom_new: (a: number, b: number, c: number, d: number) => [number, number, number];
    readonly ligeritovmdoom_rgba_bytes: (a: number) => [number, number];
    readonly ligeritovmdoom_tick: (a: number, b: number) => [number, number, number];
    readonly ligeritovmdoom_tick_with_gas_limit: (a: number, b: number, c: number) => [number, number, number];
    readonly ligeritovmlogicprover_fast_gpu_gkr: (a: number) => number;
    readonly ligeritovmlogicprover_init_webgpu: (a: number) => any;
    readonly ligeritovmlogicprover_new: (a: number, b: number) => [number, number, number];
    readonly ligeritovmlogicprover_set_fast_gpu_gkr: (a: number, b: number) => void;
    readonly ligeritovmlogicprover_step_and_prove: (a: number, b: number, c: number, d: number) => [number, number, number];
    readonly ligeritovmlogicprover_step_and_prove_batch: (a: number, b: number, c: number, d: number, e: number) => [number, number, number];
    readonly ligeritovmlogicprover_step_and_prove_batch_async: (a: number, b: number, c: number, d: number, e: number) => any;
    readonly ligeritovmlogicprover_step_and_prove_only_batch_async: (a: number, b: number, c: number, d: number, e: number) => any;
    readonly ligeritovmlogicprover_webgpu_adapter: (a: number) => [number, number];
    readonly ligeritovmlogicprover_webgpu_adapter_name: (a: number) => [number, number];
    readonly ligeritovmlogicprover_webgpu_error: (a: number) => [number, number];
    readonly ligeritovmlogicverifier_inspect_payload: (a: number, b: number, c: number) => [number, number, number, number];
    readonly ligeritovmlogicverifier_new: (a: number, b: number) => [number, number, number];
    readonly ligeritovmlogicverifier_run_bitflip_audit: (a: number, b: number, c: number) => [number, number, number, number];
    readonly ligeritovmlogicverifier_run_faulty_frame_audit: (a: number, b: number, c: number) => [number, number, number, number];
    readonly ligeritovmlogicverifier_run_forged_prove_audit: (a: number, b: number, c: number) => [number, number, number, number];
    readonly ligeritovmlogicverifier_run_replay_audit: (a: number, b: number, c: number, d: number, e: number) => [number, number, number, number];
    readonly ligeritovmlogicverifier_run_wrong_guest_audit: (a: number, b: number, c: number, d: number, e: number) => [number, number, number, number];
    readonly ligeritovmlogicverifier_verify_payload: (a: number, b: number, c: number) => [number, number, number];
    readonly prove: (a: number, b: number, c: number, d: number, e: number) => [number, number, number, number];
    readonly verify: (a: number, b: number, c: number, d: number, e: number) => [number, number, number];
    readonly wbg_rayon_poolbuilder_build: (a: number) => void;
    readonly wbg_rayon_poolbuilder_mainJS: (a: number) => any;
    readonly wbg_rayon_poolbuilder_numThreads: (a: number) => number;
    readonly wbg_rayon_poolbuilder_receiver: (a: number) => number;
    readonly wbg_rayon_start_worker: (a: number) => void;
    readonly webgpuligeritoprover_adapter_name: (a: number) => [number, number];
    readonly webgpuligeritoprover_backend: (a: number) => [number, number];
    readonly webgpuligeritoprover_create: () => any;
    readonly webgpuligeritoprover_max_buffer_size: (a: number) => bigint;
    readonly webgpuligeritoprover_max_storage_buffer_binding_size: (a: number) => number;
    readonly webgpuligeritoprover_prove: (a: number, b: number, c: number, d: number, e: number, f: number) => any;
    readonly webgpuligeritoprover_prove_postcard: (a: number, b: number, c: number, d: number, e: number, f: number) => any;
    readonly webgpuligeritoprover_prove_with_evaluations_postcard: (a: number, b: number, c: number, d: number, e: number, f: number, g: number, h: number, i: number, j: number, k: number, l: number) => any;
    readonly webgpuligeritoprover_prove_zk_postcard: (a: number, b: number, c: number, d: number, e: number, f: number, g: number, h: number, i: number, j: number, k: number, l: number, m: number) => any;
    readonly wasm_bindgen_e3c0b8c11305c2___convert__closures_____invoke___js_sys_555293cdc28e193b___Function_fn_wasm_bindgen_e3c0b8c11305c2___JsValue_____wasm_bindgen_e3c0b8c11305c2___sys__Undefined___js_sys_555293cdc28e193b___Function_fn_wasm_bindgen_e3c0b8c11305c2___JsValue_____wasm_bindgen_e3c0b8c11305c2___sys__Undefined_______true_: (a: number, b: number, c: any, d: any) => void;
    readonly wasm_bindgen_e3c0b8c11305c2___convert__closures_____invoke___wasm_bindgen_e3c0b8c11305c2___JsValue__core_c07061ee534f5fd6___result__Result_____wasm_bindgen_e3c0b8c11305c2___JsError___true_: (a: number, b: number, c: any) => [number, number];
    readonly wasm_bindgen_e3c0b8c11305c2___convert__closures_____invoke___js_sys_555293cdc28e193b___futures__task__wait_async_polyfill__MessageEvent______true_: (a: number, b: number, c: any) => void;
    readonly wasm_bindgen_e3c0b8c11305c2___convert__closures_____invoke___wasm_bindgen_e3c0b8c11305c2___JsValue______true_: (a: number, b: number, c: any) => void;
    readonly memory: WebAssembly.Memory;
    readonly __wbindgen_malloc: (a: number, b: number) => number;
    readonly __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
    readonly __wbindgen_exn_store: (a: number) => void;
    readonly __externref_table_alloc: () => number;
    readonly __wbindgen_externrefs: WebAssembly.Table;
    readonly __wbindgen_free: (a: number, b: number, c: number) => void;
    readonly __wbindgen_destroy_closure: (a: number, b: number) => void;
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
