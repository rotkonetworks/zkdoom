/* @ts-self-types="./zkdoom_rv32i_wasm.d.ts" */
import { startWorkers } from './snippets/wasm-bindgen-rayon-38edf6e439f6d70d/src/workerHelpers.no-bundler.js';


/**
 * Real 1993 DOOM (`doomgeneric` + `doom1.wad`) executing pure RV32IM on `ligerito_vm::FastMachine`.
 */
export class LigeritoVmDoom {
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        LigeritoVmDoomFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_ligeritovmdoom_free(ptr, 0);
    }
    /**
     * @returns {number}
     */
    get code_instrs() {
        const ret = wasm.__wbg_get_ligeritovmdoom_code_instrs(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @returns {number}
     */
    get height() {
        const ret = wasm.__wbg_get_ligeritovmdoom_height(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @returns {number}
     */
    get init_alu_gas() {
        const ret = wasm.__wbg_get_ligeritovmdoom_init_alu_gas(this.__wbg_ptr);
        return ret;
    }
    /**
     * @returns {number}
     */
    get init_branch_gas() {
        const ret = wasm.__wbg_get_ligeritovmdoom_init_branch_gas(this.__wbg_ptr);
        return ret;
    }
    /**
     * @returns {number}
     */
    get init_cycles() {
        const ret = wasm.__wbg_get_ligeritovmdoom_init_cycles(this.__wbg_ptr);
        return ret;
    }
    /**
     * @returns {number}
     */
    get init_gas() {
        const ret = wasm.__wbg_get_ligeritovmdoom_init_gas(this.__wbg_ptr);
        return ret;
    }
    /**
     * @returns {number}
     */
    get init_ms() {
        const ret = wasm.__wbg_get_ligeritovmdoom_init_ms(this.__wbg_ptr);
        return ret;
    }
    /**
     * @returns {number}
     */
    get init_muldiv_gas() {
        const ret = wasm.__wbg_get_ligeritovmdoom_init_muldiv_gas(this.__wbg_ptr);
        return ret;
    }
    /**
     * @returns {number}
     */
    get init_ram_gas() {
        const ret = wasm.__wbg_get_ligeritovmdoom_init_ram_gas(this.__wbg_ptr);
        return ret;
    }
    /**
     * @returns {number}
     */
    get peak_tic_gas() {
        const ret = wasm.__wbg_get_ligeritovmdoom_peak_tic_gas(this.__wbg_ptr);
        return ret;
    }
    /**
     * @returns {number}
     */
    get total_cycles() {
        const ret = wasm.__wbg_get_ligeritovmdoom_total_cycles(this.__wbg_ptr);
        return ret;
    }
    /**
     * @returns {number}
     */
    get total_gas() {
        const ret = wasm.__wbg_get_ligeritovmdoom_total_gas(this.__wbg_ptr);
        return ret;
    }
    /**
     * @returns {number}
     */
    get total_tics() {
        const ret = wasm.__wbg_get_ligeritovmdoom_total_tics(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @returns {number}
     */
    get width() {
        const ret = wasm.__wbg_get_ligeritovmdoom_width(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @returns {string}
     */
    console_tail() {
        let deferred1_0;
        let deferred1_1;
        try {
            const ret = wasm.ligeritovmdoom_console_tail(this.__wbg_ptr);
            deferred1_0 = ret[0];
            deferred1_1 = ret[1];
            return getStringFromWasm0(ret[0], ret[1]);
        } finally {
            wasm.__wbindgen_free(deferred1_0, deferred1_1, 1);
        }
    }
    /**
     * @param {Uint8Array} elf_bytes
     * @param {Uint8Array} wad_bytes
     */
    constructor(elf_bytes, wad_bytes) {
        const ptr0 = passArray8ToWasm0(elf_bytes, wasm.__wbindgen_malloc);
        const len0 = WASM_VECTOR_LEN;
        const ptr1 = passArray8ToWasm0(wad_bytes, wasm.__wbindgen_malloc);
        const len1 = WASM_VECTOR_LEN;
        const ret = wasm.ligeritovmdoom_new(ptr0, len0, ptr1, len1);
        if (ret[2]) {
            throw takeFromExternrefTable0(ret[1]);
        }
        this.__wbg_ptr = ret[0];
        LigeritoVmDoomFinalization.register(this, this.__wbg_ptr, this);
        return this;
    }
    /**
     * @returns {Uint8Array}
     */
    rgba_bytes() {
        const ret = wasm.ligeritovmdoom_rgba_bytes(this.__wbg_ptr);
        var v1 = getArrayU8FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 1, 1);
        return v1;
    }
    /**
     * @param {number} keymask
     * @returns {TickStats}
     */
    tick(keymask) {
        const ret = wasm.ligeritovmdoom_tick(this.__wbg_ptr, keymask);
        if (ret[2]) {
            throw takeFromExternrefTable0(ret[1]);
        }
        return TickStats.__wrap(ret[0]);
    }
    /**
     * @param {number} keymask
     * @param {number} gas_limit
     * @returns {TickStats}
     */
    tick_with_gas_limit(keymask, gas_limit) {
        const ret = wasm.ligeritovmdoom_tick_with_gas_limit(this.__wbg_ptr, keymask, gas_limit);
        if (ret[2]) {
            throw takeFromExternrefTable0(ret[1]);
        }
        return TickStats.__wrap(ret[0]);
    }
    /**
     * @param {number} arg0
     */
    set code_instrs(arg0) {
        wasm.__wbg_set_ligeritovmdoom_code_instrs(this.__wbg_ptr, arg0);
    }
    /**
     * @param {number} arg0
     */
    set height(arg0) {
        wasm.__wbg_set_ligeritovmdoom_height(this.__wbg_ptr, arg0);
    }
    /**
     * @param {number} arg0
     */
    set init_alu_gas(arg0) {
        wasm.__wbg_set_ligeritovmdoom_init_alu_gas(this.__wbg_ptr, arg0);
    }
    /**
     * @param {number} arg0
     */
    set init_branch_gas(arg0) {
        wasm.__wbg_set_ligeritovmdoom_init_branch_gas(this.__wbg_ptr, arg0);
    }
    /**
     * @param {number} arg0
     */
    set init_cycles(arg0) {
        wasm.__wbg_set_ligeritovmdoom_init_cycles(this.__wbg_ptr, arg0);
    }
    /**
     * @param {number} arg0
     */
    set init_gas(arg0) {
        wasm.__wbg_set_ligeritovmdoom_init_gas(this.__wbg_ptr, arg0);
    }
    /**
     * @param {number} arg0
     */
    set init_ms(arg0) {
        wasm.__wbg_set_ligeritovmdoom_init_ms(this.__wbg_ptr, arg0);
    }
    /**
     * @param {number} arg0
     */
    set init_muldiv_gas(arg0) {
        wasm.__wbg_set_ligeritovmdoom_init_muldiv_gas(this.__wbg_ptr, arg0);
    }
    /**
     * @param {number} arg0
     */
    set init_ram_gas(arg0) {
        wasm.__wbg_set_ligeritovmdoom_init_ram_gas(this.__wbg_ptr, arg0);
    }
    /**
     * @param {number} arg0
     */
    set peak_tic_gas(arg0) {
        wasm.__wbg_set_ligeritovmdoom_peak_tic_gas(this.__wbg_ptr, arg0);
    }
    /**
     * @param {number} arg0
     */
    set total_cycles(arg0) {
        wasm.__wbg_set_ligeritovmdoom_total_cycles(this.__wbg_ptr, arg0);
    }
    /**
     * @param {number} arg0
     */
    set total_gas(arg0) {
        wasm.__wbg_set_ligeritovmdoom_total_gas(this.__wbg_ptr, arg0);
    }
    /**
     * @param {number} arg0
     */
    set total_tics(arg0) {
        wasm.__wbg_set_ligeritovmdoom_total_tics(this.__wbg_ptr, arg0);
    }
    /**
     * @param {number} arg0
     */
    set width(arg0) {
        wasm.__wbg_set_ligeritovmdoom_width(this.__wbg_ptr, arg0);
    }
}
if (Symbol.dispose) LigeritoVmDoom.prototype[Symbol.dispose] = LigeritoVmDoom.prototype.free;

/**
 * Stateful RV32I DOOM game-logic prover backed directly by `ligerito_vm::prove_vm` + `verify_vm`.
 */
export class LigeritoVmLogicProver {
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        LigeritoVmLogicProverFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_ligeritovmlogicprover_free(ptr, 0);
    }
    /**
     * Current value of the fast GPU GKR prover flag.
     * @returns {boolean}
     */
    fast_gpu_gkr() {
        const ret = wasm.ligeritovmlogicprover_fast_gpu_gkr(this.__wbg_ptr);
        return ret !== 0;
    }
    /**
     * Try to bring up a resident WebGPU BitZ prover (shared `wgpu::Device` +
     * `WebGpuProver` + `WebGpuGkrProver`). Returns `true` on success and keeps
     * `self` on the CPU path otherwise; proving never fails just because the
     * GPU adapter is unavailable.
     * @returns {Promise<boolean>}
     */
    init_webgpu() {
        const ret = wasm.ligeritovmlogicprover_init_webgpu(this.__wbg_ptr);
        return ret;
    }
    /**
     * @param {Uint8Array} logic_elf_bytes
     */
    constructor(logic_elf_bytes) {
        const ptr0 = passArray8ToWasm0(logic_elf_bytes, wasm.__wbindgen_malloc);
        const len0 = WASM_VECTOR_LEN;
        const ret = wasm.ligeritovmlogicprover_new(ptr0, len0);
        if (ret[2]) {
            throw takeFromExternrefTable0(ret[1]);
        }
        this.__wbg_ptr = ret[0];
        LigeritoVmLogicProverFinalization.register(this, this.__wbg_ptr, this);
        return this;
    }
    /**
     * Toggle the fast GPU GKR prover flag live on the resident WebGPU prover.
     * @param {boolean} enabled
     */
    set_fast_gpu_gkr(enabled) {
        wasm.ligeritovmlogicprover_set_fast_gpu_gkr(this.__wbg_ptr, enabled);
    }
    /**
     * @param {number} input_mask
     * @param {boolean} hvzk
     * @param {boolean} experimental
     * @returns {LogicProofStats}
     */
    step_and_prove(input_mask, hvzk, experimental) {
        const ret = wasm.ligeritovmlogicprover_step_and_prove(this.__wbg_ptr, input_mask, hvzk, experimental);
        if (ret[2]) {
            throw takeFromExternrefTable0(ret[1]);
        }
        return LogicProofStats.__wrap(ret[0]);
    }
    /**
     * @param {number} input_mask
     * @param {number} num_tics
     * @param {boolean} experimental
     * @param {number} log_inv_rate
     * @returns {LogicProofStats}
     */
    step_and_prove_batch(input_mask, num_tics, experimental, log_inv_rate) {
        const ret = wasm.ligeritovmlogicprover_step_and_prove_batch(this.__wbg_ptr, input_mask, num_tics, experimental, log_inv_rate);
        if (ret[2]) {
            throw takeFromExternrefTable0(ret[1]);
        }
        return LogicProofStats.__wrap(ret[0]);
    }
    /**
     * Async proving path: uses the resident WebGPU prover when bound and
     * falls back to the synchronous CPU prover otherwise (same prepare /
     * verify / commit pipeline as the sync path).
     * @param {number} input_mask
     * @param {number} num_tics
     * @param {boolean} experimental
     * @param {number} log_inv_rate
     * @returns {Promise<LogicProofStats>}
     */
    step_and_prove_batch_async(input_mask, num_tics, experimental, log_inv_rate) {
        const ret = wasm.ligeritovmlogicprover_step_and_prove_batch_async(this.__wbg_ptr, input_mask, num_tics, experimental, log_inv_rate);
        return ret;
    }
    /**
     * Async pipelined prove-only path: proves the batch (WebGPU when bound, else CPU),
     * optimistically commits `self.ram` so batch `N+1` can begin immediately, and returns
     * all `LogicProofStats` fields plus `verified: false` and `proof_payload: Uint8Array`
     * for parallel verification in [`LigeritoVmLogicVerifier::verify_payload`].
     * @param {number} input_mask
     * @param {number} num_tics
     * @param {boolean} experimental
     * @param {number} log_inv_rate
     * @returns {Promise<any>}
     */
    step_and_prove_only_batch_async(input_mask, num_tics, experimental, log_inv_rate) {
        const ret = wasm.ligeritovmlogicprover_step_and_prove_only_batch_async(this.__wbg_ptr, input_mask, num_tics, experimental, log_inv_rate);
        return ret;
    }
    /**
     * `"webgpu"` when a resident GPU prover is bound, else `"cpu"`.
     * @returns {string}
     */
    webgpu_adapter() {
        let deferred1_0;
        let deferred1_1;
        try {
            const ret = wasm.ligeritovmlogicprover_webgpu_adapter(this.__wbg_ptr);
            deferred1_0 = ret[0];
            deferred1_1 = ret[1];
            return getStringFromWasm0(ret[0], ret[1]);
        } finally {
            wasm.__wbindgen_free(deferred1_0, deferred1_1, 1);
        }
    }
    /**
     * Human-readable WebGPU adapter name and device type (e.g. `"AMD ... (DiscreteGpu)"`).
     * @returns {string | undefined}
     */
    webgpu_adapter_name() {
        const ret = wasm.ligeritovmlogicprover_webgpu_adapter_name(this.__wbg_ptr);
        let v1;
        if (ret[0] !== 0) {
            v1 = getStringFromWasm0(ret[0], ret[1]);
            wasm.__wbindgen_free(ret[0], ret[1] * 1, 1);
        }
        return v1;
    }
    /**
     * Last error returned by `init_webgpu()`, if initialization failed.
     * @returns {string | undefined}
     */
    webgpu_error() {
        const ret = wasm.ligeritovmlogicprover_webgpu_error(this.__wbg_ptr);
        let v1;
        if (ret[0] !== 0) {
            v1 = getStringFromWasm0(ret[0], ret[1]);
            wasm.__wbindgen_free(ret[0], ret[1] * 1, 1);
        }
        return v1;
    }
}
if (Symbol.dispose) LigeritoVmLogicProver.prototype[Symbol.dispose] = LigeritoVmLogicProver.prototype.free;

/**
 * Standalone verifier for pipelined proof verification inside a dedicated Web Worker.
 */
export class LigeritoVmLogicVerifier {
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        LigeritoVmLogicVerifierFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_ligeritovmlogicverifier_free(ptr, 0);
    }
    /**
     * Decode a serialized [`ProofPayload`] and return live cryptographic metadata
     * (Merkle commitment roots, policy, PC, state hash, gas, ammo RAM, proof counts).
     * @param {Uint8Array} payload
     * @returns {string}
     */
    inspect_payload(payload) {
        let deferred3_0;
        let deferred3_1;
        try {
            const ptr0 = passArray8ToWasm0(payload, wasm.__wbindgen_malloc);
            const len0 = WASM_VECTOR_LEN;
            const ret = wasm.ligeritovmlogicverifier_inspect_payload(this.__wbg_ptr, ptr0, len0);
            var ptr2 = ret[0];
            var len2 = ret[1];
            if (ret[3]) {
                ptr2 = 0; len2 = 0;
                throw takeFromExternrefTable0(ret[2]);
            }
            deferred3_0 = ptr2;
            deferred3_1 = len2;
            return getStringFromWasm0(ptr2, len2);
        } finally {
            wasm.__wbindgen_free(deferred3_0, deferred3_1, 1);
        }
    }
    /**
     * @param {Uint8Array} logic_elf
     */
    constructor(logic_elf) {
        const ptr0 = passArray8ToWasm0(logic_elf, wasm.__wbindgen_malloc);
        const len0 = WASM_VECTOR_LEN;
        const ret = wasm.ligeritovmlogicverifier_new(ptr0, len0);
        if (ret[2]) {
            throw takeFromExternrefTable0(ret[1]);
        }
        this.__wbg_ptr = ret[0];
        LigeritoVmLogicVerifierFinalization.register(this, this.__wbg_ptr, this);
        return this;
    }
    /**
     * Flip a single bit across 8 independent cryptographic fields of an honest proof
     * and confirm every mutation fails cryptographic verification (`verify_vm_bitz:`).
     * @param {Uint8Array} honest_payload
     * @returns {string}
     */
    run_bitflip_audit(honest_payload) {
        let deferred3_0;
        let deferred3_1;
        try {
            const ptr0 = passArray8ToWasm0(honest_payload, wasm.__wbindgen_malloc);
            const len0 = WASM_VECTOR_LEN;
            const ret = wasm.ligeritovmlogicverifier_run_bitflip_audit(this.__wbg_ptr, ptr0, len0);
            var ptr2 = ret[0];
            var len2 = ret[1];
            if (ret[3]) {
                ptr2 = 0; len2 = 0;
                throw takeFromExternrefTable0(ret[2]);
            }
            deferred3_0 = ptr2;
            deferred3_1 = len2;
            return getStringFromWasm0(ptr2, len2);
        } finally {
            wasm.__wbindgen_free(deferred3_0, deferred3_1, 1);
        }
    }
    /**
     * Run a live adversarial faulty-frame soundness audit on an honest serialized payload.
     * Confirms the honest payload verifies, then tampers 6 independent fields and confirms
     * every forged frame is cryptographically rejected (`verify_vm_bitz:`).
     * @param {Uint8Array} honest_payload
     * @returns {string}
     */
    run_faulty_frame_audit(honest_payload) {
        let deferred3_0;
        let deferred3_1;
        try {
            const ptr0 = passArray8ToWasm0(honest_payload, wasm.__wbindgen_malloc);
            const len0 = WASM_VECTOR_LEN;
            const ret = wasm.ligeritovmlogicverifier_run_faulty_frame_audit(this.__wbg_ptr, ptr0, len0);
            var ptr2 = ret[0];
            var len2 = ret[1];
            if (ret[3]) {
                ptr2 = 0; len2 = 0;
                throw takeFromExternrefTable0(ret[2]);
            }
            deferred3_0 = ptr2;
            deferred3_1 = len2;
            return getStringFromWasm0(ptr2, len2);
        } finally {
            wasm.__wbindgen_free(deferred3_0, deferred3_1, 1);
        }
    }
    /**
     * Instantiate a fresh local prover and confirm it refuses to produce proofs
     * for 3 unsatisfiable forged statements (state_hash, ammo_ram, gas).
     * @param {Uint8Array} logic_elf
     * @returns {string}
     */
    run_forged_prove_audit(logic_elf) {
        let deferred3_0;
        let deferred3_1;
        try {
            const ptr0 = passArray8ToWasm0(logic_elf, wasm.__wbindgen_malloc);
            const len0 = WASM_VECTOR_LEN;
            const ret = wasm.ligeritovmlogicverifier_run_forged_prove_audit(this.__wbg_ptr, ptr0, len0);
            var ptr2 = ret[0];
            var len2 = ret[1];
            if (ret[3]) {
                ptr2 = 0; len2 = 0;
                throw takeFromExternrefTable0(ret[2]);
            }
            deferred3_0 = ptr2;
            deferred3_1 = len2;
            return getStringFromWasm0(ptr2, len2);
        } finally {
            wasm.__wbindgen_free(deferred3_0, deferred3_1, 1);
        }
    }
    /**
     * Cross-swap proofs between two distinct verified batches and confirm both
     * substitutions fail cryptographic verification (`verify_vm_bitz:`).
     * @param {Uint8Array} payload_a
     * @param {Uint8Array} payload_b
     * @returns {string}
     */
    run_replay_audit(payload_a, payload_b) {
        let deferred4_0;
        let deferred4_1;
        try {
            const ptr0 = passArray8ToWasm0(payload_a, wasm.__wbindgen_malloc);
            const len0 = WASM_VECTOR_LEN;
            const ptr1 = passArray8ToWasm0(payload_b, wasm.__wbindgen_malloc);
            const len1 = WASM_VECTOR_LEN;
            const ret = wasm.ligeritovmlogicverifier_run_replay_audit(this.__wbg_ptr, ptr0, len0, ptr1, len1);
            var ptr3 = ret[0];
            var len3 = ret[1];
            if (ret[3]) {
                ptr3 = 0; len3 = 0;
                throw takeFromExternrefTable0(ret[2]);
            }
            deferred4_0 = ptr3;
            deferred4_1 = len3;
            return getStringFromWasm0(ptr3, len3);
        } finally {
            wasm.__wbindgen_free(deferred4_0, deferred4_1, 1);
        }
    }
    /**
     * Confirm an honest proof verifies for `self` yet fails cryptographically
     * against a verifier instantiated for a different guest ELF binary.
     * @param {Uint8Array} honest_payload
     * @param {Uint8Array} other_elf
     * @returns {string}
     */
    run_wrong_guest_audit(honest_payload, other_elf) {
        let deferred4_0;
        let deferred4_1;
        try {
            const ptr0 = passArray8ToWasm0(honest_payload, wasm.__wbindgen_malloc);
            const len0 = WASM_VECTOR_LEN;
            const ptr1 = passArray8ToWasm0(other_elf, wasm.__wbindgen_malloc);
            const len1 = WASM_VECTOR_LEN;
            const ret = wasm.ligeritovmlogicverifier_run_wrong_guest_audit(this.__wbg_ptr, ptr0, len0, ptr1, len1);
            var ptr3 = ret[0];
            var len3 = ret[1];
            if (ret[3]) {
                ptr3 = 0; len3 = 0;
                throw takeFromExternrefTable0(ret[2]);
            }
            deferred4_0 = ptr3;
            deferred4_1 = len3;
            return getStringFromWasm0(ptr3, len3);
        } finally {
            wasm.__wbindgen_free(deferred4_0, deferred4_1, 1);
        }
    }
    /**
     * @param {Uint8Array} payload
     * @returns {VerifyPayloadResult}
     */
    verify_payload(payload) {
        const ptr0 = passArray8ToWasm0(payload, wasm.__wbindgen_malloc);
        const len0 = WASM_VECTOR_LEN;
        const ret = wasm.ligeritovmlogicverifier_verify_payload(this.__wbg_ptr, ptr0, len0);
        if (ret[2]) {
            throw takeFromExternrefTable0(ret[1]);
        }
        return VerifyPayloadResult.__wrap(ret[0]);
    }
}
if (Symbol.dispose) LigeritoVmLogicVerifier.prototype[Symbol.dispose] = LigeritoVmLogicVerifier.prototype.free;

/**
 * Statistics returned by a real full-step `ligerito-vm` proof over `doom_logic_rv32i.elf`.
 */
export class LogicProofStats {
    static __wrap(ptr) {
        const obj = Object.create(LogicProofStats.prototype);
        obj.__wbg_ptr = ptr;
        LogicProofStatsFinalization.register(obj, obj.__wbg_ptr, obj);
        return obj;
    }
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        LogicProofStatsFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_logicproofstats_free(ptr, 0);
    }
    /**
     * @returns {number}
     */
    get ammo() {
        const ret = wasm.__wbg_get_logicproofstats_ammo(this.__wbg_ptr);
        return ret;
    }
    /**
     * @returns {number}
     */
    get angle() {
        const ret = wasm.__wbg_get_logicproofstats_angle(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @returns {number}
     */
    get cycles() {
        const ret = wasm.__wbg_get_logicproofstats_cycles(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @returns {number}
     */
    get gas_used() {
        const ret = wasm.__wbg_get_logicproofstats_gas_used(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @returns {number}
     */
    get kills() {
        const ret = wasm.__wbg_get_logicproofstats_kills(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @returns {number}
     */
    get log1() {
        const ret = wasm.__wbg_get_logicproofstats_log1(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @returns {number}
     */
    get log2() {
        const ret = wasm.__wbg_get_logicproofstats_log2(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @returns {number}
     */
    get log_inv_rate() {
        const ret = wasm.__wbg_get_logicproofstats_log_inv_rate(this.__wbg_ptr);
        return ret;
    }
    /**
     * @returns {number}
     */
    get num_cycles_padded() {
        const ret = wasm.__wbg_get_logicproofstats_num_cycles_padded(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @returns {number}
     */
    get num_instrs() {
        const ret = wasm.__wbg_get_logicproofstats_num_instrs(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @returns {boolean}
     */
    get ok() {
        const ret = wasm.__wbg_get_logicproofstats_ok(this.__wbg_ptr);
        return ret !== 0;
    }
    /**
     * @returns {number}
     */
    get proof_bytes() {
        const ret = wasm.__wbg_get_logicproofstats_proof_bytes(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @returns {number}
     */
    get prove_ms() {
        const ret = wasm.__wbg_get_logicproofstats_prove_ms(this.__wbg_ptr);
        return ret;
    }
    /**
     * @returns {number}
     */
    get px() {
        const ret = wasm.__wbg_get_logicproofstats_px(this.__wbg_ptr);
        return ret;
    }
    /**
     * @returns {number}
     */
    get py() {
        const ret = wasm.__wbg_get_logicproofstats_py(this.__wbg_ptr);
        return ret;
    }
    /**
     * @returns {number}
     */
    get state_hash() {
        const ret = wasm.__wbg_get_logicproofstats_state_hash(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @returns {number}
     */
    get tics_proved() {
        const ret = wasm.__wbg_get_logicproofstats_tics_proved(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @returns {number}
     */
    get verify_ms() {
        const ret = wasm.__wbg_get_logicproofstats_verify_ms(this.__wbg_ptr);
        return ret;
    }
    /**
     * @param {number} arg0
     */
    set ammo(arg0) {
        wasm.__wbg_set_logicproofstats_ammo(this.__wbg_ptr, arg0);
    }
    /**
     * @param {number} arg0
     */
    set angle(arg0) {
        wasm.__wbg_set_logicproofstats_angle(this.__wbg_ptr, arg0);
    }
    /**
     * @param {number} arg0
     */
    set cycles(arg0) {
        wasm.__wbg_set_logicproofstats_cycles(this.__wbg_ptr, arg0);
    }
    /**
     * @param {number} arg0
     */
    set gas_used(arg0) {
        wasm.__wbg_set_logicproofstats_gas_used(this.__wbg_ptr, arg0);
    }
    /**
     * @param {number} arg0
     */
    set kills(arg0) {
        wasm.__wbg_set_logicproofstats_kills(this.__wbg_ptr, arg0);
    }
    /**
     * @param {number} arg0
     */
    set log1(arg0) {
        wasm.__wbg_set_logicproofstats_log1(this.__wbg_ptr, arg0);
    }
    /**
     * @param {number} arg0
     */
    set log2(arg0) {
        wasm.__wbg_set_logicproofstats_log2(this.__wbg_ptr, arg0);
    }
    /**
     * @param {number} arg0
     */
    set log_inv_rate(arg0) {
        wasm.__wbg_set_logicproofstats_log_inv_rate(this.__wbg_ptr, arg0);
    }
    /**
     * @param {number} arg0
     */
    set num_cycles_padded(arg0) {
        wasm.__wbg_set_logicproofstats_num_cycles_padded(this.__wbg_ptr, arg0);
    }
    /**
     * @param {number} arg0
     */
    set num_instrs(arg0) {
        wasm.__wbg_set_logicproofstats_num_instrs(this.__wbg_ptr, arg0);
    }
    /**
     * @param {boolean} arg0
     */
    set ok(arg0) {
        wasm.__wbg_set_logicproofstats_ok(this.__wbg_ptr, arg0);
    }
    /**
     * @param {number} arg0
     */
    set proof_bytes(arg0) {
        wasm.__wbg_set_logicproofstats_proof_bytes(this.__wbg_ptr, arg0);
    }
    /**
     * @param {number} arg0
     */
    set prove_ms(arg0) {
        wasm.__wbg_set_logicproofstats_prove_ms(this.__wbg_ptr, arg0);
    }
    /**
     * @param {number} arg0
     */
    set px(arg0) {
        wasm.__wbg_set_logicproofstats_px(this.__wbg_ptr, arg0);
    }
    /**
     * @param {number} arg0
     */
    set py(arg0) {
        wasm.__wbg_set_logicproofstats_py(this.__wbg_ptr, arg0);
    }
    /**
     * @param {number} arg0
     */
    set state_hash(arg0) {
        wasm.__wbg_set_logicproofstats_state_hash(this.__wbg_ptr, arg0);
    }
    /**
     * @param {number} arg0
     */
    set tics_proved(arg0) {
        wasm.__wbg_set_logicproofstats_tics_proved(this.__wbg_ptr, arg0);
    }
    /**
     * @param {number} arg0
     */
    set verify_ms(arg0) {
        wasm.__wbg_set_logicproofstats_verify_ms(this.__wbg_ptr, arg0);
    }
}
if (Symbol.dispose) LogicProofStats.prototype[Symbol.dispose] = LogicProofStats.prototype.free;

/**
 * Statistics returned from a single real 1993 DOOM tic on `ligerito-vm`.
 */
export class TickStats {
    static __wrap(ptr) {
        const obj = Object.create(TickStats.prototype);
        obj.__wbg_ptr = ptr;
        TickStatsFinalization.register(obj, obj.__wbg_ptr, obj);
        return obj;
    }
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        TickStatsFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_tickstats_free(ptr, 0);
    }
    /**
     * @returns {number}
     */
    get alu_gas() {
        const ret = wasm.__wbg_get_tickstats_alu_gas(this.__wbg_ptr);
        return ret;
    }
    /**
     * @returns {number}
     */
    get branch_gas() {
        const ret = wasm.__wbg_get_tickstats_branch_gas(this.__wbg_ptr);
        return ret;
    }
    /**
     * @returns {number}
     */
    get cycles() {
        const ret = wasm.__wbg_get_tickstats_cycles(this.__wbg_ptr);
        return ret;
    }
    /**
     * @returns {number}
     */
    get frame_hash() {
        const ret = wasm.__wbg_get_tickstats_frame_hash(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @returns {number}
     */
    get gas() {
        const ret = wasm.__wbg_get_tickstats_gas(this.__wbg_ptr);
        return ret;
    }
    /**
     * @returns {number}
     */
    get ms() {
        const ret = wasm.__wbg_get_tickstats_ms(this.__wbg_ptr);
        return ret;
    }
    /**
     * @returns {number}
     */
    get muldiv_gas() {
        const ret = wasm.__wbg_get_tickstats_muldiv_gas(this.__wbg_ptr);
        return ret;
    }
    /**
     * @returns {boolean}
     */
    get out_of_gas() {
        const ret = wasm.__wbg_get_tickstats_out_of_gas(this.__wbg_ptr);
        return ret !== 0;
    }
    /**
     * @returns {number}
     */
    get ram_gas() {
        const ret = wasm.__wbg_get_tickstats_ram_gas(this.__wbg_ptr);
        return ret;
    }
    /**
     * @param {number} arg0
     */
    set alu_gas(arg0) {
        wasm.__wbg_set_tickstats_alu_gas(this.__wbg_ptr, arg0);
    }
    /**
     * @param {number} arg0
     */
    set branch_gas(arg0) {
        wasm.__wbg_set_tickstats_branch_gas(this.__wbg_ptr, arg0);
    }
    /**
     * @param {number} arg0
     */
    set cycles(arg0) {
        wasm.__wbg_set_tickstats_cycles(this.__wbg_ptr, arg0);
    }
    /**
     * @param {number} arg0
     */
    set frame_hash(arg0) {
        wasm.__wbg_set_tickstats_frame_hash(this.__wbg_ptr, arg0);
    }
    /**
     * @param {number} arg0
     */
    set gas(arg0) {
        wasm.__wbg_set_tickstats_gas(this.__wbg_ptr, arg0);
    }
    /**
     * @param {number} arg0
     */
    set ms(arg0) {
        wasm.__wbg_set_tickstats_ms(this.__wbg_ptr, arg0);
    }
    /**
     * @param {number} arg0
     */
    set muldiv_gas(arg0) {
        wasm.__wbg_set_tickstats_muldiv_gas(this.__wbg_ptr, arg0);
    }
    /**
     * @param {boolean} arg0
     */
    set out_of_gas(arg0) {
        wasm.__wbg_set_tickstats_out_of_gas(this.__wbg_ptr, arg0);
    }
    /**
     * @param {number} arg0
     */
    set ram_gas(arg0) {
        wasm.__wbg_set_tickstats_ram_gas(this.__wbg_ptr, arg0);
    }
}
if (Symbol.dispose) TickStats.prototype[Symbol.dispose] = TickStats.prototype.free;

/**
 * Result returned by [`LigeritoVmLogicVerifier::verify_payload`].
 */
export class VerifyPayloadResult {
    static __wrap(ptr) {
        const obj = Object.create(VerifyPayloadResult.prototype);
        obj.__wbg_ptr = ptr;
        VerifyPayloadResultFinalization.register(obj, obj.__wbg_ptr, obj);
        return obj;
    }
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        VerifyPayloadResultFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_verifypayloadresult_free(ptr, 0);
    }
    /**
     * @returns {boolean}
     */
    get ok() {
        const ret = wasm.__wbg_get_verifypayloadresult_ok(this.__wbg_ptr);
        return ret !== 0;
    }
    /**
     * @returns {number}
     */
    get state_hash() {
        const ret = wasm.__wbg_get_verifypayloadresult_state_hash(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @returns {number}
     */
    get verify_ms() {
        const ret = wasm.__wbg_get_verifypayloadresult_verify_ms(this.__wbg_ptr);
        return ret;
    }
    /**
     * @param {boolean} arg0
     */
    set ok(arg0) {
        wasm.__wbg_set_verifypayloadresult_ok(this.__wbg_ptr, arg0);
    }
    /**
     * @param {number} arg0
     */
    set state_hash(arg0) {
        wasm.__wbg_set_verifypayloadresult_state_hash(this.__wbg_ptr, arg0);
    }
    /**
     * @param {number} arg0
     */
    set verify_ms(arg0) {
        wasm.__wbg_set_verifypayloadresult_verify_ms(this.__wbg_ptr, arg0);
    }
}
if (Symbol.dispose) VerifyPayloadResult.prototype[Symbol.dispose] = VerifyPayloadResult.prototype.free;

/**
 * Persistent browser WebGPU Ligerito prover sharing one `GPUDevice` and compiled WGSL pipelines.
 */
export class WebGpuLigeritoProver {
    static __wrap(ptr) {
        const obj = Object.create(WebGpuLigeritoProver.prototype);
        obj.__wbg_ptr = ptr;
        WebGpuLigeritoProverFinalization.register(obj, obj.__wbg_ptr, obj);
        return obj;
    }
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        WebGpuLigeritoProverFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_webgpuligeritoprover_free(ptr, 0);
    }
    /**
     * Active WebGPU adapter name.
     * @returns {string}
     */
    adapter_name() {
        let deferred1_0;
        let deferred1_1;
        try {
            const ret = wasm.webgpuligeritoprover_adapter_name(this.__wbg_ptr);
            deferred1_0 = ret[0];
            deferred1_1 = ret[1];
            return getStringFromWasm0(ret[0], ret[1]);
        } finally {
            wasm.__wbindgen_free(deferred1_0, deferred1_1, 1);
        }
    }
    /**
     * Active wgpu backend name (e.g. `"BrowserWebGpu"`).
     * @returns {string}
     */
    backend() {
        let deferred1_0;
        let deferred1_1;
        try {
            const ret = wasm.webgpuligeritoprover_backend(this.__wbg_ptr);
            deferred1_0 = ret[0];
            deferred1_1 = ret[1];
            return getStringFromWasm0(ret[0], ret[1]);
        } finally {
            wasm.__wbindgen_free(deferred1_0, deferred1_1, 1);
        }
    }
    /**
     * Request a high-performance WebGPU adapter and compile Ligerito's WGSL compute pipelines.
     * @returns {Promise<WebGpuLigeritoProver>}
     */
    static create() {
        const ret = wasm.webgpuligeritoprover_create();
        return ret;
    }
    /**
     * Probed `max_buffer_size` in bytes.
     * @returns {bigint}
     */
    max_buffer_size() {
        const ret = wasm.webgpuligeritoprover_max_buffer_size(this.__wbg_ptr);
        return BigInt.asUintN(64, ret);
    }
    /**
     * Probed `max_storage_buffer_binding_size` in bytes.
     * @returns {number}
     */
    max_storage_buffer_binding_size() {
        const ret = wasm.webgpuligeritoprover_max_storage_buffer_binding_size(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * Prove a `BinaryElem32` polynomial on WebGPU and return bincode-serialized proof bytes
     * (async GPU drop-in for `prove()`).
     * @param {Uint32Array} polynomial
     * @param {number} config_size
     * @param {string | null} [transcript]
     * @returns {Promise<Uint8Array>}
     */
    prove(polynomial, config_size, transcript) {
        const ptr0 = passArray32ToWasm0(polynomial, wasm.__wbindgen_malloc);
        const len0 = WASM_VECTOR_LEN;
        var ptr1 = isLikeNone(transcript) ? 0 : passStringToWasm0(transcript, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        var len1 = WASM_VECTOR_LEN;
        const ret = wasm.webgpuligeritoprover_prove(this.__wbg_ptr, ptr0, len0, config_size, ptr1, len1);
        return ret;
    }
    /**
     * Prove a `BinaryElem32` polynomial on WebGPU and return `postcard`-serialized proof bytes.
     * @param {Uint32Array} polynomial
     * @param {number} config_size
     * @param {string | null} [transcript]
     * @returns {Promise<Uint8Array>}
     */
    prove_postcard(polynomial, config_size, transcript) {
        const ptr0 = passArray32ToWasm0(polynomial, wasm.__wbindgen_malloc);
        const len0 = WASM_VECTOR_LEN;
        var ptr1 = isLikeNone(transcript) ? 0 : passStringToWasm0(transcript, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        var len1 = WASM_VECTOR_LEN;
        const ret = wasm.webgpuligeritoprover_prove_postcard(this.__wbg_ptr, ptr0, len0, config_size, ptr1, len1);
        return ret;
    }
    /**
     * Prove a `BinaryElem32` polynomial with explicit evaluation claims on WebGPU and return
     * `postcard`-serialized `FinalizedLigeritoProof` bytes.
     * @param {Uint32Array} polynomial
     * @param {Uint32Array} eval_indices
     * @param {number} config_size
     * @param {string} stmt_label
     * @param {Uint8Array} stmt
     * @param {string | null} [transcript]
     * @returns {Promise<Uint8Array>}
     */
    prove_with_evaluations_postcard(polynomial, eval_indices, config_size, stmt_label, stmt, transcript) {
        const ptr0 = passArray32ToWasm0(polynomial, wasm.__wbindgen_malloc);
        const len0 = WASM_VECTOR_LEN;
        const ptr1 = passArray32ToWasm0(eval_indices, wasm.__wbindgen_malloc);
        const len1 = WASM_VECTOR_LEN;
        const ptr2 = passStringToWasm0(stmt_label, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len2 = WASM_VECTOR_LEN;
        const ptr3 = passArray8ToWasm0(stmt, wasm.__wbindgen_malloc);
        const len3 = WASM_VECTOR_LEN;
        var ptr4 = isLikeNone(transcript) ? 0 : passStringToWasm0(transcript, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        var len4 = WASM_VECTOR_LEN;
        const ret = wasm.webgpuligeritoprover_prove_with_evaluations_postcard(this.__wbg_ptr, ptr0, len0, ptr1, len1, config_size, ptr2, len2, ptr3, len3, ptr4, len4);
        return ret;
    }
    /**
     * Prove an HVZK `ZkLayout` commitment with public evaluation claims on WebGPU and return
     * `postcard`-serialized `FinalizedLigeritoProof` bytes (matching `zkdoom` HVZK schemes).
     * @param {Uint32Array} public_words
     * @param {Uint32Array} private_witness
     * @param {number} config_size
     * @param {number} public_rows
     * @param {string} stmt_label
     * @param {Uint8Array} stmt
     * @param {string | null} [transcript]
     * @returns {Promise<Uint8Array>}
     */
    prove_zk_postcard(public_words, private_witness, config_size, public_rows, stmt_label, stmt, transcript) {
        const ptr0 = passArray32ToWasm0(public_words, wasm.__wbindgen_malloc);
        const len0 = WASM_VECTOR_LEN;
        const ptr1 = passArray32ToWasm0(private_witness, wasm.__wbindgen_malloc);
        const len1 = WASM_VECTOR_LEN;
        const ptr2 = passStringToWasm0(stmt_label, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len2 = WASM_VECTOR_LEN;
        const ptr3 = passArray8ToWasm0(stmt, wasm.__wbindgen_malloc);
        const len3 = WASM_VECTOR_LEN;
        var ptr4 = isLikeNone(transcript) ? 0 : passStringToWasm0(transcript, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        var len4 = WASM_VECTOR_LEN;
        const ret = wasm.webgpuligeritoprover_prove_zk_postcard(this.__wbg_ptr, ptr0, len0, ptr1, len1, config_size, public_rows, ptr2, len2, ptr3, len3, ptr4, len4);
        return ret;
    }
}
if (Symbol.dispose) WebGpuLigeritoProver.prototype[Symbol.dispose] = WebGpuLigeritoProver.prototype.free;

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
 * @param {number} config_size
 * @param {bigint} seed
 * @param {string | null} [transcript]
 * @returns {Uint8Array}
 */
export function generate_and_prove(config_size, seed, transcript) {
    var ptr0 = isLikeNone(transcript) ? 0 : passStringToWasm0(transcript, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    var len0 = WASM_VECTOR_LEN;
    const ret = wasm.generate_and_prove(config_size, seed, ptr0, len0);
    if (ret[3]) {
        throw takeFromExternrefTable0(ret[2]);
    }
    var v2 = getArrayU8FromWasm0(ret[0], ret[1]).slice();
    wasm.__wbindgen_free(ret[0], ret[1] * 1, 1);
    return v2;
}

/**
 * Get the expected polynomial size for a given config
 *
 * # Example (JavaScript)
 * ```javascript
 * const size = get_polynomial_size(12); // Returns 4096 (2^12)
 * ```
 * @param {number} config_size
 * @returns {number}
 */
export function get_polynomial_size(config_size) {
    const ret = wasm.get_polynomial_size(config_size);
    if (ret[2]) {
        throw takeFromExternrefTable0(ret[1]);
    }
    return ret[0] >>> 0;
}

/**
 * Initialize the WASM module (sets up panic hook for better error messages)
 */
export function init() {
    wasm.init();
}

/**
 * @param {number} num_threads
 * @returns {Promise<any>}
 */
export function initThreadPool(num_threads) {
    const ret = wasm.initThreadPool(num_threads);
    return ret;
}

/**
 * Check whether a WebGPU adapter is available in the current browser context.
 * @returns {Promise<boolean>}
 */
export function is_webgpu_available() {
    const ret = wasm.is_webgpu_available();
    return ret;
}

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
 * @param {Uint32Array} polynomial
 * @param {number} config_size
 * @param {string | null} [transcript]
 * @returns {Uint8Array}
 */
export function prove(polynomial, config_size, transcript) {
    const ptr0 = passArray32ToWasm0(polynomial, wasm.__wbindgen_malloc);
    const len0 = WASM_VECTOR_LEN;
    var ptr1 = isLikeNone(transcript) ? 0 : passStringToWasm0(transcript, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    var len1 = WASM_VECTOR_LEN;
    const ret = wasm.prove(ptr0, len0, config_size, ptr1, len1);
    if (ret[3]) {
        throw takeFromExternrefTable0(ret[2]);
    }
    var v3 = getArrayU8FromWasm0(ret[0], ret[1]).slice();
    wasm.__wbindgen_free(ret[0], ret[1] * 1, 1);
    return v3;
}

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
 * @param {Uint8Array} proof_bytes
 * @param {number} config_size
 * @param {string | null} [transcript]
 * @returns {boolean}
 */
export function verify(proof_bytes, config_size, transcript) {
    const ptr0 = passArray8ToWasm0(proof_bytes, wasm.__wbindgen_malloc);
    const len0 = WASM_VECTOR_LEN;
    var ptr1 = isLikeNone(transcript) ? 0 : passStringToWasm0(transcript, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    var len1 = WASM_VECTOR_LEN;
    const ret = wasm.verify(ptr0, len0, config_size, ptr1, len1);
    if (ret[2]) {
        throw takeFromExternrefTable0(ret[1]);
    }
    return ret[0] !== 0;
}

export class wbg_rayon_PoolBuilder {
    static __wrap(ptr) {
        const obj = Object.create(wbg_rayon_PoolBuilder.prototype);
        obj.__wbg_ptr = ptr;
        wbg_rayon_PoolBuilderFinalization.register(obj, obj.__wbg_ptr, obj);
        return obj;
    }
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        wbg_rayon_PoolBuilderFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_wbg_rayon_poolbuilder_free(ptr, 0);
    }
    build() {
        wasm.wbg_rayon_poolbuilder_build(this.__wbg_ptr);
    }
    /**
     * @returns {string}
     */
    mainJS() {
        const ret = wasm.wbg_rayon_poolbuilder_mainJS(this.__wbg_ptr);
        return ret;
    }
    /**
     * @returns {number}
     */
    numThreads() {
        const ret = wasm.wbg_rayon_poolbuilder_numThreads(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @returns {number}
     */
    receiver() {
        const ret = wasm.wbg_rayon_poolbuilder_receiver(this.__wbg_ptr);
        return ret >>> 0;
    }
}
if (Symbol.dispose) wbg_rayon_PoolBuilder.prototype[Symbol.dispose] = wbg_rayon_PoolBuilder.prototype.free;

/**
 * @param {number} receiver
 */
export function wbg_rayon_start_worker(receiver) {
    wasm.wbg_rayon_start_worker(receiver);
}
function __wbg_get_imports(memory) {
    const import0 = {
        __proto__: null,
        __wbg_Window_412fe051c1aa1519: function(arg0) {
            const ret = arg0.Window;
            return ret;
        },
        __wbg_WorkerGlobalScope_349300f9b277afe1: function(arg0) {
            const ret = arg0.WorkerGlobalScope;
            return ret;
        },
        __wbg___wbindgen_debug_string_4687d8d8c2017d52: function(arg0, arg1) {
            const ret = debugString(arg1);
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32(arg0 + 4 * 1, len1, true);
            getDataViewMemory0().setInt32(arg0 + 4 * 0, ptr1, true);
        },
        __wbg___wbindgen_is_function_1f9d30630b8b1d3d: function(arg0) {
            const ret = typeof(arg0) === 'function';
            return ret;
        },
        __wbg___wbindgen_is_null_e343b7d08827ba72: function(arg0) {
            const ret = arg0 === null;
            return ret;
        },
        __wbg___wbindgen_is_object_3c45d4f2dde4e749: function(arg0) {
            const val = arg0;
            const ret = typeof(val) === 'object' && val !== null;
            return ret;
        },
        __wbg___wbindgen_is_string_90b56bc79aad6f6c: function(arg0) {
            const ret = typeof(arg0) === 'string';
            return ret;
        },
        __wbg___wbindgen_is_undefined_8865fb403f8fe9d8: function(arg0) {
            const ret = arg0 === undefined;
            return ret;
        },
        __wbg___wbindgen_memory_caa4a6165639c8b5: function() {
            const ret = wasm.memory;
            return ret;
        },
        __wbg___wbindgen_module_7115fb14045f9891: function() {
            const ret = wasmModule;
            return ret;
        },
        __wbg___wbindgen_rethrow_cb2e88c6b2a16733: function(arg0) {
            throw arg0;
        },
        __wbg___wbindgen_throw_41e9ee4f547fc59a: function(arg0, arg1) {
            throw new Error(getStringFromWasm0(arg0, arg1));
        },
        __wbg__wbg_cb_unref_dcc1a90847f04c41: function(arg0) {
            arg0._wbg_cb_unref();
        },
        __wbg_async_9c5ef1f056e09ade: function(arg0) {
            const ret = arg0.async;
            return ret;
        },
        __wbg_beginComputePass_097033d61ef8af0f: function(arg0, arg1) {
            const ret = arg0.beginComputePass(arg1);
            return ret;
        },
        __wbg_buffer_56ec2905a66f58b9: function(arg0) {
            const ret = arg0.buffer;
            return ret;
        },
        __wbg_buffer_7afc7cca4d0cf036: function(arg0) {
            const ret = arg0.buffer;
            return ret;
        },
        __wbg_call_187d372bd5fdd4aa: function() { return handleError(function (arg0, arg1, arg2) {
            const ret = arg0.call(arg1, arg2);
            return ret;
        }, arguments); },
        __wbg_clearBuffer_b956d6f74b685656: function(arg0, arg1, arg2) {
            arg0.clearBuffer(arg1, arg2);
        },
        __wbg_clearBuffer_dbbf872f42431e3b: function(arg0, arg1, arg2, arg3) {
            arg0.clearBuffer(arg1, arg2, arg3);
        },
        __wbg_copyBufferToBuffer_99ba10ae51f20b8a: function() { return handleError(function (arg0, arg1, arg2, arg3, arg4, arg5) {
            arg0.copyBufferToBuffer(arg1, arg2, arg3, arg4, arg5);
        }, arguments); },
        __wbg_createBindGroupLayout_1d37ac0dabfbed28: function() { return handleError(function (arg0, arg1) {
            const ret = arg0.createBindGroupLayout(arg1);
            return ret;
        }, arguments); },
        __wbg_createBindGroup_3bccbd7517f0708e: function(arg0, arg1) {
            const ret = arg0.createBindGroup(arg1);
            return ret;
        },
        __wbg_createBuffer_24b346170c9f54c8: function() { return handleError(function (arg0, arg1) {
            const ret = arg0.createBuffer(arg1);
            return ret;
        }, arguments); },
        __wbg_createCommandEncoder_48a406baaa084912: function(arg0, arg1) {
            const ret = arg0.createCommandEncoder(arg1);
            return ret;
        },
        __wbg_createComputePipeline_4efb4ca205a4b557: function(arg0, arg1) {
            const ret = arg0.createComputePipeline(arg1);
            return ret;
        },
        __wbg_createPipelineLayout_f668b6fbdf877ab3: function(arg0, arg1) {
            const ret = arg0.createPipelineLayout(arg1);
            return ret;
        },
        __wbg_createShaderModule_1b0812f3a4503221: function(arg0, arg1) {
            const ret = arg0.createShaderModule(arg1);
            return ret;
        },
        __wbg_crypto_38df2bab126b63dc: function(arg0) {
            const ret = arg0.crypto;
            return ret;
        },
        __wbg_data_1eb88471f3ec41b4: function(arg0) {
            const ret = arg0.data;
            return ret;
        },
        __wbg_dispatchWorkgroups_1b750cb68e2eb693: function(arg0, arg1, arg2, arg3) {
            arg0.dispatchWorkgroups(arg1 >>> 0, arg2 >>> 0, arg3 >>> 0);
        },
        __wbg_end_fd65a01a19361ec7: function(arg0) {
            arg0.end();
        },
        __wbg_error_757e9472f8410341: function(arg0, arg1) {
            let deferred0_0;
            let deferred0_1;
            try {
                deferred0_0 = arg0;
                deferred0_1 = arg1;
                console.error(getStringFromWasm0(arg0, arg1));
            } finally {
                wasm.__wbindgen_free(deferred0_0, deferred0_1, 1);
            }
        },
        __wbg_finish_2440fb64e53f7d5a: function(arg0, arg1) {
            const ret = arg0.finish(arg1);
            return ret;
        },
        __wbg_finish_4b40810f0b577bc2: function(arg0) {
            const ret = arg0.finish();
            return ret;
        },
        __wbg_getMappedRange_55878eb97535ca19: function() { return handleError(function (arg0, arg1, arg2) {
            const ret = arg0.getMappedRange(arg1, arg2);
            return ret;
        }, arguments); },
        __wbg_getRandomValues_c44a50d8cfdaebeb: function() { return handleError(function (arg0, arg1) {
            arg0.getRandomValues(arg1);
        }, arguments); },
        __wbg_gpu_bafbc1407fe850fb: function(arg0) {
            const ret = arg0.gpu;
            return ret;
        },
        __wbg_instanceof_GpuAdapter_aff4b0f95a6c1c3e: function(arg0) {
            let result;
            try {
                result = arg0 instanceof GPUAdapter;
            } catch (_) {
                result = false;
            }
            const ret = result;
            return ret;
        },
        __wbg_instanceof_Window_82d71df4eddf88bc: function(arg0) {
            let result;
            try {
                result = arg0 instanceof Window;
            } catch (_) {
                result = false;
            }
            const ret = result;
            return ret;
        },
        __wbg_label_4b6427d9045e3926: function(arg0, arg1) {
            const ret = arg1.label;
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32(arg0 + 4 * 1, len1, true);
            getDataViewMemory0().setInt32(arg0 + 4 * 0, ptr1, true);
        },
        __wbg_length_7f3c00c40364105e: function(arg0) {
            const ret = arg0.length;
            return ret;
        },
        __wbg_limits_805a5a24eacdef89: function(arg0) {
            const ret = arg0.limits;
            return ret;
        },
        __wbg_log_311f60f5a3671347: function(arg0, arg1) {
            console.log(getStringFromWasm0(arg0, arg1));
        },
        __wbg_logicproofstats_new: function(arg0) {
            const ret = LogicProofStats.__wrap(arg0);
            return ret;
        },
        __wbg_mapAsync_f7fe2e4825742580: function(arg0, arg1, arg2, arg3) {
            const ret = arg0.mapAsync(arg1 >>> 0, arg2, arg3);
            return ret;
        },
        __wbg_maxBindGroups_aeb19ade452446c6: function(arg0) {
            const ret = arg0.maxBindGroups;
            return ret;
        },
        __wbg_maxBindingsPerBindGroup_56b9cd783b976459: function(arg0) {
            const ret = arg0.maxBindingsPerBindGroup;
            return ret;
        },
        __wbg_maxBufferSize_b9cfa105ccd49524: function(arg0) {
            const ret = arg0.maxBufferSize;
            return ret;
        },
        __wbg_maxColorAttachmentBytesPerSample_3853759407ab3c40: function(arg0) {
            const ret = arg0.maxColorAttachmentBytesPerSample;
            return ret;
        },
        __wbg_maxColorAttachments_a9a3c5bc728fb56f: function(arg0) {
            const ret = arg0.maxColorAttachments;
            return ret;
        },
        __wbg_maxComputeInvocationsPerWorkgroup_732f87215035d9e5: function(arg0) {
            const ret = arg0.maxComputeInvocationsPerWorkgroup;
            return ret;
        },
        __wbg_maxComputeWorkgroupSizeX_4f1d6552edeba82a: function(arg0) {
            const ret = arg0.maxComputeWorkgroupSizeX;
            return ret;
        },
        __wbg_maxComputeWorkgroupSizeY_170c377843fcdda9: function(arg0) {
            const ret = arg0.maxComputeWorkgroupSizeY;
            return ret;
        },
        __wbg_maxComputeWorkgroupSizeZ_78bd13bc9226bc99: function(arg0) {
            const ret = arg0.maxComputeWorkgroupSizeZ;
            return ret;
        },
        __wbg_maxComputeWorkgroupStorageSize_0a6873ffe86d432d: function(arg0) {
            const ret = arg0.maxComputeWorkgroupStorageSize;
            return ret;
        },
        __wbg_maxComputeWorkgroupsPerDimension_7f64fa252d98d9e0: function(arg0) {
            const ret = arg0.maxComputeWorkgroupsPerDimension;
            return ret;
        },
        __wbg_maxDynamicStorageBuffersPerPipelineLayout_548c4d8427692343: function(arg0) {
            const ret = arg0.maxDynamicStorageBuffersPerPipelineLayout;
            return ret;
        },
        __wbg_maxDynamicUniformBuffersPerPipelineLayout_575f81e5a619fda4: function(arg0) {
            const ret = arg0.maxDynamicUniformBuffersPerPipelineLayout;
            return ret;
        },
        __wbg_maxSampledTexturesPerShaderStage_4b0d0d0deb7f9173: function(arg0) {
            const ret = arg0.maxSampledTexturesPerShaderStage;
            return ret;
        },
        __wbg_maxSamplersPerShaderStage_122e1c314b7d5f0e: function(arg0) {
            const ret = arg0.maxSamplersPerShaderStage;
            return ret;
        },
        __wbg_maxStorageBufferBindingSize_69368e8c4a720d65: function(arg0) {
            const ret = arg0.maxStorageBufferBindingSize;
            return ret;
        },
        __wbg_maxStorageBuffersPerShaderStage_483da9a48e09b2cd: function(arg0) {
            const ret = arg0.maxStorageBuffersPerShaderStage;
            return ret;
        },
        __wbg_maxStorageTexturesPerShaderStage_825095cb824c2a90: function(arg0) {
            const ret = arg0.maxStorageTexturesPerShaderStage;
            return ret;
        },
        __wbg_maxTextureArrayLayers_311d9cd973092ad3: function(arg0) {
            const ret = arg0.maxTextureArrayLayers;
            return ret;
        },
        __wbg_maxTextureDimension1D_f14696527b4dd4c9: function(arg0) {
            const ret = arg0.maxTextureDimension1D;
            return ret;
        },
        __wbg_maxTextureDimension2D_8a888981a9a496a3: function(arg0) {
            const ret = arg0.maxTextureDimension2D;
            return ret;
        },
        __wbg_maxTextureDimension3D_af7a8c47b3a93760: function(arg0) {
            const ret = arg0.maxTextureDimension3D;
            return ret;
        },
        __wbg_maxUniformBufferBindingSize_5cab04d98886e7d3: function(arg0) {
            const ret = arg0.maxUniformBufferBindingSize;
            return ret;
        },
        __wbg_maxUniformBuffersPerShaderStage_14f4345c06c80500: function(arg0) {
            const ret = arg0.maxUniformBuffersPerShaderStage;
            return ret;
        },
        __wbg_maxVertexAttributes_73ce901689262af1: function(arg0) {
            const ret = arg0.maxVertexAttributes;
            return ret;
        },
        __wbg_maxVertexBufferArrayStride_4cb22981054e6df0: function(arg0) {
            const ret = arg0.maxVertexBufferArrayStride;
            return ret;
        },
        __wbg_maxVertexBuffers_a6df2bc183ca7af0: function(arg0) {
            const ret = arg0.maxVertexBuffers;
            return ret;
        },
        __wbg_minStorageBufferOffsetAlignment_2039bfddd5b42bd9: function(arg0) {
            const ret = arg0.minStorageBufferOffsetAlignment;
            return ret;
        },
        __wbg_minUniformBufferOffsetAlignment_4366c5e24c3a2e2f: function(arg0) {
            const ret = arg0.minUniformBufferOffsetAlignment;
            return ret;
        },
        __wbg_msCrypto_bd5a034af96bcba6: function(arg0) {
            const ret = arg0.msCrypto;
            return ret;
        },
        __wbg_navigator_2156486643462a87: function(arg0) {
            const ret = arg0.navigator;
            return ret;
        },
        __wbg_navigator_c9bce48d4b578c9c: function(arg0) {
            const ret = arg0.navigator;
            return ret;
        },
        __wbg_new_227d7c05414eb861: function() {
            const ret = new Error();
            return ret;
        },
        __wbg_new_320e2e208176b20f: function(arg0) {
            const ret = new Int32Array(arg0);
            return ret;
        },
        __wbg_new_5502aad30c185fc8: function(arg0, arg1) {
            try {
                var state0 = {a: arg0, b: arg1};
                var cb0 = (arg0, arg1) => {
                    const a = state0.a;
                    state0.a = 0;
                    try {
                        return wasm_bindgen_e3c0b8c11305c2___convert__closures_____invoke___js_sys_555293cdc28e193b___Function_fn_wasm_bindgen_e3c0b8c11305c2___JsValue_____wasm_bindgen_e3c0b8c11305c2___sys__Undefined___js_sys_555293cdc28e193b___Function_fn_wasm_bindgen_e3c0b8c11305c2___JsValue_____wasm_bindgen_e3c0b8c11305c2___sys__Undefined_______true_(a, state0.b, arg0, arg1);
                    } finally {
                        state0.a = a;
                    }
                };
                const ret = new Promise(cb0);
                return ret;
            } finally {
                state0.a = 0;
            }
        },
        __wbg_new_617a8cdb8bb1130e: function() {
            const ret = new Object();
            return ret;
        },
        __wbg_new_ee2291f50781bf1d: function() {
            const ret = new Array();
            return ret;
        },
        __wbg_new_from_slice_9a868026ffa4208a: function(arg0, arg1) {
            const ret = new Uint8Array(getArrayU8FromWasm0(arg0, arg1));
            return ret;
        },
        __wbg_new_typed_b01cb72a8af741a3: function(arg0, arg1) {
            try {
                var state0 = {a: arg0, b: arg1};
                var cb0 = (arg0, arg1) => {
                    const a = state0.a;
                    state0.a = 0;
                    try {
                        return wasm_bindgen_e3c0b8c11305c2___convert__closures_____invoke___js_sys_555293cdc28e193b___Function_fn_wasm_bindgen_e3c0b8c11305c2___JsValue_____wasm_bindgen_e3c0b8c11305c2___sys__Undefined___js_sys_555293cdc28e193b___Function_fn_wasm_bindgen_e3c0b8c11305c2___JsValue_____wasm_bindgen_e3c0b8c11305c2___sys__Undefined_______true_(a, state0.b, arg0, arg1);
                    } finally {
                        state0.a = a;
                    }
                };
                const ret = new Promise(cb0);
                return ret;
            } finally {
                state0.a = 0;
            }
        },
        __wbg_new_with_byte_offset_and_length_2f5d7fc2a828b74d: function(arg0, arg1, arg2) {
            const ret = new Uint8Array(arg0, arg1 >>> 0, arg2 >>> 0);
            return ret;
        },
        __wbg_new_with_length_3da0ad195f6f63ba: function(arg0) {
            const ret = new Uint8Array(arg0 >>> 0);
            return ret;
        },
        __wbg_new_worker_a8233ca9ce254a09: function(arg0, arg1) {
            const ret = new Worker(getStringFromWasm0(arg0, arg1));
            return ret;
        },
        __wbg_node_84ea875411254db1: function(arg0) {
            const ret = arg0.node;
            return ret;
        },
        __wbg_now_aa4ccb83129e9e55: function() {
            const ret = Date.now();
            return ret;
        },
        __wbg_of_dde0b9d3265685ee: function(arg0, arg1, arg2) {
            const ret = Array.of(arg0, arg1, arg2);
            return ret;
        },
        __wbg_postMessage_46095c3ed2a3651d: function() { return handleError(function (arg0, arg1) {
            arg0.postMessage(arg1);
        }, arguments); },
        __wbg_process_44c7a14e11e9f69e: function(arg0) {
            const ret = arg0.process;
            return ret;
        },
        __wbg_prototypesetcall_bc27214492979395: function(arg0, arg1, arg2) {
            Uint8Array.prototype.set.call(getArrayU8FromWasm0(arg0, arg1), arg2);
        },
        __wbg_push_2baf45db356cf468: function(arg0, arg1) {
            const ret = arg0.push(arg1);
            return ret;
        },
        __wbg_queueMicrotask_9833f9a49df95a49: function(arg0) {
            const ret = arg0.queueMicrotask;
            return ret;
        },
        __wbg_queueMicrotask_a72f977e97f23c5f: function(arg0) {
            queueMicrotask(arg0);
        },
        __wbg_queue_3e40156d83b9183e: function(arg0) {
            const ret = arg0.queue;
            return ret;
        },
        __wbg_randomFillSync_6c25eac9869eb53c: function() { return handleError(function (arg0, arg1) {
            arg0.randomFillSync(arg1);
        }, arguments); },
        __wbg_requestAdapter_245da40985c2fdc5: function(arg0, arg1) {
            const ret = arg0.requestAdapter(arg1);
            return ret;
        },
        __wbg_requestDevice_28434913a23418c4: function(arg0, arg1) {
            const ret = arg0.requestDevice(arg1);
            return ret;
        },
        __wbg_require_b4edbdcf3e2a1ef0: function() { return handleError(function () {
            const ret = module.require;
            return ret;
        }, arguments); },
        __wbg_resolve_0076e10020304ede: function(arg0) {
            const ret = Promise.resolve(arg0);
            return ret;
        },
        __wbg_setBindGroup_98f0303f15c3cfb4: function() { return handleError(function (arg0, arg1, arg2, arg3, arg4, arg5, arg6) {
            arg0.setBindGroup(arg1 >>> 0, arg2, getArrayU32FromWasm0(arg3, arg4), arg5, arg6 >>> 0);
        }, arguments); },
        __wbg_setBindGroup_bc67abae8c962082: function(arg0, arg1, arg2) {
            arg0.setBindGroup(arg1 >>> 0, arg2);
        },
        __wbg_setPipeline_0c34cc40ab8d6499: function(arg0, arg1) {
            arg0.setPipeline(arg1);
        },
        __wbg_set_145a351398b48c65: function() { return handleError(function (arg0, arg1, arg2) {
            const ret = Reflect.set(arg0, arg1, arg2);
            return ret;
        }, arguments); },
        __wbg_set_34d08fd992d43d61: function(arg0, arg1, arg2) {
            arg0.set(arg1, arg2 >>> 0);
        },
        __wbg_set_access_1cc7ab8607a9643c: function(arg0, arg1) {
            arg0.access = __wbindgen_enum_GpuStorageTextureAccess[arg1];
        },
        __wbg_set_beginning_of_pass_write_index_ac45c363336c24c7: function(arg0, arg1) {
            arg0.beginningOfPassWriteIndex = arg1 >>> 0;
        },
        __wbg_set_bind_group_layouts_b4667372bdcee99f: function(arg0, arg1) {
            arg0.bindGroupLayouts = arg1;
        },
        __wbg_set_binding_0a48264269982c5e: function(arg0, arg1) {
            arg0.binding = arg1 >>> 0;
        },
        __wbg_set_binding_15ab1e2c74990b25: function(arg0, arg1) {
            arg0.binding = arg1 >>> 0;
        },
        __wbg_set_buffer_3b3e4c4a884d1610: function(arg0, arg1) {
            arg0.buffer = arg1;
        },
        __wbg_set_buffer_ff433f6fc0bcc260: function(arg0, arg1) {
            arg0.buffer = arg1;
        },
        __wbg_set_code_c616b86ce504e24a: function(arg0, arg1, arg2) {
            arg0.code = getStringFromWasm0(arg1, arg2);
        },
        __wbg_set_compute_7c274f1347709d07: function(arg0, arg1) {
            arg0.compute = arg1;
        },
        __wbg_set_end_of_pass_write_index_c60088bc589e6882: function(arg0, arg1) {
            arg0.endOfPassWriteIndex = arg1 >>> 0;
        },
        __wbg_set_entries_bfc700c1f97eec0b: function(arg0, arg1) {
            arg0.entries = arg1;
        },
        __wbg_set_entries_f07df780e3613292: function(arg0, arg1) {
            arg0.entries = arg1;
        },
        __wbg_set_entry_point_aa503b3bb9fed987: function(arg0, arg1, arg2) {
            arg0.entryPoint = getStringFromWasm0(arg1, arg2);
        },
        __wbg_set_format_b8158198b657d617: function(arg0, arg1) {
            arg0.format = __wbindgen_enum_GpuTextureFormat[arg1];
        },
        __wbg_set_has_dynamic_offset_4d5601049080763e: function(arg0, arg1) {
            arg0.hasDynamicOffset = arg1 !== 0;
        },
        __wbg_set_label_392dc66ad76d942d: function(arg0, arg1, arg2) {
            arg0.label = getStringFromWasm0(arg1, arg2);
        },
        __wbg_set_label_3e06143ad04772ae: function(arg0, arg1, arg2) {
            arg0.label = getStringFromWasm0(arg1, arg2);
        },
        __wbg_set_label_50f397060b5b5610: function(arg0, arg1, arg2) {
            arg0.label = getStringFromWasm0(arg1, arg2);
        },
        __wbg_set_label_68e2953cfd33a5a5: function(arg0, arg1, arg2) {
            arg0.label = getStringFromWasm0(arg1, arg2);
        },
        __wbg_set_label_76c4f74a38ff9bcd: function(arg0, arg1, arg2) {
            arg0.label = getStringFromWasm0(arg1, arg2);
        },
        __wbg_set_label_79484ec4d6d85bbf: function(arg0, arg1, arg2) {
            arg0.label = getStringFromWasm0(arg1, arg2);
        },
        __wbg_set_label_861c8e348e26599d: function(arg0, arg1, arg2) {
            arg0.label = getStringFromWasm0(arg1, arg2);
        },
        __wbg_set_label_d1b6a326332d0520: function(arg0, arg1, arg2) {
            arg0.label = getStringFromWasm0(arg1, arg2);
        },
        __wbg_set_label_d687cfb9a30329c8: function(arg0, arg1, arg2) {
            arg0.label = getStringFromWasm0(arg1, arg2);
        },
        __wbg_set_label_e345704005fb385b: function(arg0, arg1, arg2) {
            arg0.label = getStringFromWasm0(arg1, arg2);
        },
        __wbg_set_layout_b9b36c291ee7f2e1: function(arg0, arg1) {
            arg0.layout = arg1;
        },
        __wbg_set_layout_cccbb8f794df887c: function(arg0, arg1) {
            arg0.layout = arg1;
        },
        __wbg_set_mapped_at_creation_34da9d6bf64b78d6: function(arg0, arg1) {
            arg0.mappedAtCreation = arg1 !== 0;
        },
        __wbg_set_min_binding_size_9389ad67218af140: function(arg0, arg1) {
            arg0.minBindingSize = arg1;
        },
        __wbg_set_module_5f33a55198ad797f: function(arg0, arg1) {
            arg0.module = arg1;
        },
        __wbg_set_multisampled_b526741755338725: function(arg0, arg1) {
            arg0.multisampled = arg1 !== 0;
        },
        __wbg_set_offset_1a0f95ffb7dd6f40: function(arg0, arg1) {
            arg0.offset = arg1;
        },
        __wbg_set_onmessage_6f8cd76e1fcb9e4e: function(arg0, arg1) {
            arg0.onmessage = arg1;
        },
        __wbg_set_power_preference_915480f4b9565dc2: function(arg0, arg1) {
            arg0.powerPreference = __wbindgen_enum_GpuPowerPreference[arg1];
        },
        __wbg_set_query_set_0a78c3dcb3650b2b: function(arg0, arg1) {
            arg0.querySet = arg1;
        },
        __wbg_set_required_features_42347bf311233eb6: function(arg0, arg1) {
            arg0.requiredFeatures = arg1;
        },
        __wbg_set_resource_f2d72f59cc9308fc: function(arg0, arg1) {
            arg0.resource = arg1;
        },
        __wbg_set_sample_type_6d1e240a417bdf44: function(arg0, arg1) {
            arg0.sampleType = __wbindgen_enum_GpuTextureSampleType[arg1];
        },
        __wbg_set_sampler_f864a162bad4f66f: function(arg0, arg1) {
            arg0.sampler = arg1;
        },
        __wbg_set_size_6b2fc4a0e39e4d07: function(arg0, arg1) {
            arg0.size = arg1;
        },
        __wbg_set_size_c78ae8d2e2181815: function(arg0, arg1) {
            arg0.size = arg1;
        },
        __wbg_set_storage_texture_c3919f22b211c542: function(arg0, arg1) {
            arg0.storageTexture = arg1;
        },
        __wbg_set_texture_bf820de044f0d291: function(arg0, arg1) {
            arg0.texture = arg1;
        },
        __wbg_set_timestamp_writes_b9e1d87e2f057bd1: function(arg0, arg1) {
            arg0.timestampWrites = arg1;
        },
        __wbg_set_type_40f4ae4fa32946cd: function(arg0, arg1) {
            arg0.type = __wbindgen_enum_GpuBufferBindingType[arg1];
        },
        __wbg_set_type_4f1cd48d79f4d6dc: function(arg0, arg1) {
            arg0.type = __wbindgen_enum_GpuSamplerBindingType[arg1];
        },
        __wbg_set_usage_9aa23fa1e13799a8: function(arg0, arg1) {
            arg0.usage = arg1 >>> 0;
        },
        __wbg_set_view_dimension_36c0bf530395d014: function(arg0, arg1) {
            arg0.viewDimension = __wbindgen_enum_GpuTextureViewDimension[arg1];
        },
        __wbg_set_view_dimension_553cd9fa176d06ca: function(arg0, arg1) {
            arg0.viewDimension = __wbindgen_enum_GpuTextureViewDimension[arg1];
        },
        __wbg_set_visibility_eef2d8e9608a8981: function(arg0, arg1) {
            arg0.visibility = arg1 >>> 0;
        },
        __wbg_stack_3b0d974bbf31e44f: function(arg0, arg1) {
            const ret = arg1.stack;
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32(arg0 + 4 * 1, len1, true);
            getDataViewMemory0().setInt32(arg0 + 4 * 0, ptr1, true);
        },
        __wbg_startWorkers_622cedd0d351664e: function(arg0, arg1, arg2) {
            const ret = startWorkers(arg0, arg1, wbg_rayon_PoolBuilder.__wrap(arg2));
            return ret;
        },
        __wbg_static_accessor_GLOBAL_266715b9d96ba635: function() {
            const ret = typeof global === 'undefined' ? null : global;
            return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
        },
        __wbg_static_accessor_GLOBAL_THIS_10fb7dc1ae063179: function() {
            const ret = typeof globalThis === 'undefined' ? null : globalThis;
            return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
        },
        __wbg_static_accessor_SELF_0b583911f537483a: function() {
            const ret = typeof self === 'undefined' ? null : self;
            return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
        },
        __wbg_static_accessor_URL_fac851ed3060f4eb: function() {
            const ret = import.meta.url;
            return ret;
        },
        __wbg_static_accessor_WINDOW_d7f903d1508cbdc4: function() {
            const ret = typeof window === 'undefined' ? null : window;
            return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
        },
        __wbg_subarray_002b94d5e13d1411: function(arg0, arg1, arg2) {
            const ret = arg0.subarray(arg1 >>> 0, arg2 >>> 0);
            return ret;
        },
        __wbg_submit_2521bdd9a232bca7: function(arg0, arg1) {
            arg0.submit(arg1);
        },
        __wbg_then_4e48da6c0a644c56: function(arg0, arg1, arg2) {
            const ret = arg0.then(arg1, arg2);
            return ret;
        },
        __wbg_then_c8a35d4ad59c6b8e: function(arg0, arg1) {
            const ret = arg0.then(arg1);
            return ret;
        },
        __wbg_then_c949d5a25a4e78f8: function(arg0, arg1, arg2) {
            const ret = arg0.then(arg1, arg2);
            return ret;
        },
        __wbg_then_e71170d78fcf8954: function(arg0, arg1) {
            const ret = arg0.then(arg1);
            return ret;
        },
        __wbg_unmap_815a075fd850cb73: function(arg0) {
            arg0.unmap();
        },
        __wbg_value_eb2310383eee615b: function(arg0) {
            const ret = arg0.value;
            return ret;
        },
        __wbg_versions_276b2795b1c6a219: function(arg0) {
            const ret = arg0.versions;
            return ret;
        },
        __wbg_waitAsync_69490d345f4be40f: function(arg0, arg1, arg2) {
            const ret = Atomics.waitAsync(arg0, arg1 >>> 0, arg2);
            return ret;
        },
        __wbg_waitAsync_7bc2e34d9ddb004b: function() {
            const ret = Atomics.waitAsync;
            return ret;
        },
        __wbg_webgpuligeritoprover_new: function(arg0) {
            const ret = WebGpuLigeritoProver.__wrap(arg0);
            return ret;
        },
        __wbg_writeBuffer_e8b792fb0962f30d: function() { return handleError(function (arg0, arg1, arg2, arg3, arg4, arg5) {
            arg0.writeBuffer(arg1, arg2, arg3, arg4, arg5);
        }, arguments); },
        __wbindgen_generic_0000000000000001: function(arg0, arg1) {
            // Cast intrinsic for `Closure(Closure { owned: true, function: Function { arguments: [Externref], shim_idx: 646, ret: Unit, inner_ret: Some(Unit) }, mutable: true }) -> Externref`.
            const ret = makeMutClosure(arg0, arg1, wasm_bindgen_e3c0b8c11305c2___convert__closures_____invoke___wasm_bindgen_e3c0b8c11305c2___JsValue______true_);
            return ret;
        },
        __wbindgen_generic_0000000000000002: function(arg0, arg1) {
            // Cast intrinsic for `Closure(Closure { owned: true, function: Function { arguments: [Externref], shim_idx: 710, ret: Result(Unit), inner_ret: Some(Result(Unit)) }, mutable: true }) -> Externref`.
            const ret = makeMutClosure(arg0, arg1, wasm_bindgen_e3c0b8c11305c2___convert__closures_____invoke___wasm_bindgen_e3c0b8c11305c2___JsValue__core_c07061ee534f5fd6___result__Result_____wasm_bindgen_e3c0b8c11305c2___JsError___true_);
            return ret;
        },
        __wbindgen_generic_0000000000000003: function(arg0, arg1) {
            // Cast intrinsic for `Closure(Closure { owned: true, function: Function { arguments: [Externref], shim_idx: 712, ret: Unit, inner_ret: Some(Unit) }, mutable: true }) -> Externref`.
            const ret = makeMutClosure(arg0, arg1, wasm_bindgen_e3c0b8c11305c2___convert__closures_____invoke___js_sys_555293cdc28e193b___futures__task__wait_async_polyfill__MessageEvent______true_);
            return ret;
        },
        __wbindgen_generic_0000000000000004: function(arg0) {
            // Cast intrinsic for `F64 -> Externref`.
            const ret = arg0;
            return ret;
        },
        __wbindgen_generic_0000000000000005: function(arg0, arg1) {
            // Cast intrinsic for `Ref(Slice(U8)) -> NamedExternref("Uint8Array")`.
            const ret = getArrayU8FromWasm0(arg0, arg1);
            return ret;
        },
        __wbindgen_generic_0000000000000006: function(arg0, arg1) {
            // Cast intrinsic for `Ref(String) -> Externref`.
            const ret = getStringFromWasm0(arg0, arg1);
            return ret;
        },
        __wbindgen_generic_0000000000000007: function(arg0, arg1) {
            var v0 = getArrayU8FromWasm0(arg0, arg1).slice();
            wasm.__wbindgen_free(arg0, arg1 * 1, 1);
            // Cast intrinsic for `Vector(U8) -> Externref`.
            const ret = v0;
            return ret;
        },
        __wbindgen_init_externref_table: function() {
            const table = wasm.__wbindgen_externrefs;
            const offset = table.grow(4);
            table.set(0, undefined);
            table.set(offset + 0, undefined);
            table.set(offset + 1, null);
            table.set(offset + 2, true);
            table.set(offset + 3, false);
        },
        __wbindgen_link_e38beab8ec056ba2: function(arg0) {
            const val = `onmessage = function (ev) {
                let [ia, index, value] = ev.data;
                ia = new Int32Array(ia.buffer);
                let result = Atomics.wait(ia, index, value);
                postMessage(result);
            };
            `;
            const ret = typeof URL.createObjectURL === 'undefined' ? "data:application/javascript," + encodeURIComponent(val) : URL.createObjectURL(new Blob([val], { type: "text/javascript" }));
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32(arg0 + 4 * 1, len1, true);
            getDataViewMemory0().setInt32(arg0 + 4 * 0, ptr1, true);
        },
        memory: memory || new WebAssembly.Memory({initial:23,maximum:65536,shared:true}),
    };
    return {
        __proto__: null,
        "./zkdoom_rv32i_wasm_bg.js": import0,
    };
}

function wasm_bindgen_e3c0b8c11305c2___convert__closures_____invoke___wasm_bindgen_e3c0b8c11305c2___JsValue______true_(arg0, arg1, arg2) {
    wasm.wasm_bindgen_e3c0b8c11305c2___convert__closures_____invoke___wasm_bindgen_e3c0b8c11305c2___JsValue______true_(arg0, arg1, arg2);
}

function wasm_bindgen_e3c0b8c11305c2___convert__closures_____invoke___js_sys_555293cdc28e193b___futures__task__wait_async_polyfill__MessageEvent______true_(arg0, arg1, arg2) {
    wasm.wasm_bindgen_e3c0b8c11305c2___convert__closures_____invoke___js_sys_555293cdc28e193b___futures__task__wait_async_polyfill__MessageEvent______true_(arg0, arg1, arg2);
}

function wasm_bindgen_e3c0b8c11305c2___convert__closures_____invoke___wasm_bindgen_e3c0b8c11305c2___JsValue__core_c07061ee534f5fd6___result__Result_____wasm_bindgen_e3c0b8c11305c2___JsError___true_(arg0, arg1, arg2) {
    const ret = wasm.wasm_bindgen_e3c0b8c11305c2___convert__closures_____invoke___wasm_bindgen_e3c0b8c11305c2___JsValue__core_c07061ee534f5fd6___result__Result_____wasm_bindgen_e3c0b8c11305c2___JsError___true_(arg0, arg1, arg2);
    if (ret[1]) {
        throw takeFromExternrefTable0(ret[0]);
    }
}

function wasm_bindgen_e3c0b8c11305c2___convert__closures_____invoke___js_sys_555293cdc28e193b___Function_fn_wasm_bindgen_e3c0b8c11305c2___JsValue_____wasm_bindgen_e3c0b8c11305c2___sys__Undefined___js_sys_555293cdc28e193b___Function_fn_wasm_bindgen_e3c0b8c11305c2___JsValue_____wasm_bindgen_e3c0b8c11305c2___sys__Undefined_______true_(arg0, arg1, arg2, arg3) {
    wasm.wasm_bindgen_e3c0b8c11305c2___convert__closures_____invoke___js_sys_555293cdc28e193b___Function_fn_wasm_bindgen_e3c0b8c11305c2___JsValue_____wasm_bindgen_e3c0b8c11305c2___sys__Undefined___js_sys_555293cdc28e193b___Function_fn_wasm_bindgen_e3c0b8c11305c2___JsValue_____wasm_bindgen_e3c0b8c11305c2___sys__Undefined_______true_(arg0, arg1, arg2, arg3);
}


const __wbindgen_enum_GpuBufferBindingType = ["uniform", "storage", "read-only-storage"];


const __wbindgen_enum_GpuPowerPreference = ["low-power", "high-performance"];


const __wbindgen_enum_GpuSamplerBindingType = ["filtering", "non-filtering", "comparison"];


const __wbindgen_enum_GpuStorageTextureAccess = ["write-only", "read-only", "read-write"];


const __wbindgen_enum_GpuTextureFormat = ["r8unorm", "r8snorm", "r8uint", "r8sint", "r16uint", "r16sint", "r16float", "rg8unorm", "rg8snorm", "rg8uint", "rg8sint", "r32uint", "r32sint", "r32float", "rg16uint", "rg16sint", "rg16float", "rgba8unorm", "rgba8unorm-srgb", "rgba8snorm", "rgba8uint", "rgba8sint", "bgra8unorm", "bgra8unorm-srgb", "rgb9e5ufloat", "rgb10a2uint", "rgb10a2unorm", "rg11b10ufloat", "rg32uint", "rg32sint", "rg32float", "rgba16uint", "rgba16sint", "rgba16float", "rgba32uint", "rgba32sint", "rgba32float", "stencil8", "depth16unorm", "depth24plus", "depth24plus-stencil8", "depth32float", "depth32float-stencil8", "bc1-rgba-unorm", "bc1-rgba-unorm-srgb", "bc2-rgba-unorm", "bc2-rgba-unorm-srgb", "bc3-rgba-unorm", "bc3-rgba-unorm-srgb", "bc4-r-unorm", "bc4-r-snorm", "bc5-rg-unorm", "bc5-rg-snorm", "bc6h-rgb-ufloat", "bc6h-rgb-float", "bc7-rgba-unorm", "bc7-rgba-unorm-srgb", "etc2-rgb8unorm", "etc2-rgb8unorm-srgb", "etc2-rgb8a1unorm", "etc2-rgb8a1unorm-srgb", "etc2-rgba8unorm", "etc2-rgba8unorm-srgb", "eac-r11unorm", "eac-r11snorm", "eac-rg11unorm", "eac-rg11snorm", "astc-4x4-unorm", "astc-4x4-unorm-srgb", "astc-5x4-unorm", "astc-5x4-unorm-srgb", "astc-5x5-unorm", "astc-5x5-unorm-srgb", "astc-6x5-unorm", "astc-6x5-unorm-srgb", "astc-6x6-unorm", "astc-6x6-unorm-srgb", "astc-8x5-unorm", "astc-8x5-unorm-srgb", "astc-8x6-unorm", "astc-8x6-unorm-srgb", "astc-8x8-unorm", "astc-8x8-unorm-srgb", "astc-10x5-unorm", "astc-10x5-unorm-srgb", "astc-10x6-unorm", "astc-10x6-unorm-srgb", "astc-10x8-unorm", "astc-10x8-unorm-srgb", "astc-10x10-unorm", "astc-10x10-unorm-srgb", "astc-12x10-unorm", "astc-12x10-unorm-srgb", "astc-12x12-unorm", "astc-12x12-unorm-srgb"];


const __wbindgen_enum_GpuTextureSampleType = ["float", "unfilterable-float", "depth", "sint", "uint"];


const __wbindgen_enum_GpuTextureViewDimension = ["1d", "2d", "2d-array", "cube", "cube-array", "3d"];
const LigeritoVmDoomFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_ligeritovmdoom_free(ptr, 1));
const LigeritoVmLogicProverFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_ligeritovmlogicprover_free(ptr, 1));
const LigeritoVmLogicVerifierFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_ligeritovmlogicverifier_free(ptr, 1));
const LogicProofStatsFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_logicproofstats_free(ptr, 1));
const TickStatsFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_tickstats_free(ptr, 1));
const VerifyPayloadResultFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_verifypayloadresult_free(ptr, 1));
const WebGpuLigeritoProverFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_webgpuligeritoprover_free(ptr, 1));
const wbg_rayon_PoolBuilderFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_wbg_rayon_poolbuilder_free(ptr, 1));

function addToExternrefTable0(obj) {
    const idx = wasm.__externref_table_alloc();
    wasm.__wbindgen_externrefs.set(idx, obj);
    return idx;
}

const CLOSURE_DTORS = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(state => wasm.__wbindgen_destroy_closure(state.a, state.b));

function debugString(val) {
    // primitive types
    const type = typeof val;
    if (type == 'number' || type == 'boolean' || val == null) {
        return  `${val}`;
    }
    if (type == 'string') {
        return `"${val}"`;
    }
    if (type == 'symbol') {
        const description = val.description;
        if (description == null) {
            return 'Symbol';
        } else {
            return `Symbol(${description})`;
        }
    }
    if (type == 'function') {
        const name = val.name;
        if (typeof name == 'string' && name.length > 0) {
            return `Function(${name})`;
        } else {
            return 'Function';
        }
    }
    // objects
    if (Array.isArray(val)) {
        const length = val.length;
        let debug = '[';
        if (length > 0) {
            debug += debugString(val[0]);
        }
        for(let i = 1; i < length; i++) {
            debug += ', ' + debugString(val[i]);
        }
        debug += ']';
        return debug;
    }
    // Test for built-in
    const builtInMatches = /\[object ([^\]]+)\]/.exec(toString.call(val));
    let className;
    if (builtInMatches && builtInMatches.length > 1) {
        className = builtInMatches[1];
    } else {
        // Failed to match the standard '[object ClassName]'
        return toString.call(val);
    }
    if (className == 'Object') {
        // we're a user defined class or Object
        // JSON.stringify avoids problems with cycles, and is generally much
        // easier than looping through ownProperties of `val`.
        try {
            return 'Object(' + JSON.stringify(val) + ')';
        } catch (_) {
            return 'Object';
        }
    }
    // errors
    if (val instanceof Error) {
        return `${val.name}: ${val.message}\n${val.stack}`;
    }
    // TODO we could test for more things here, like `Set`s and `Map`s.
    return className;
}

function getArrayU32FromWasm0(ptr, len) {
    ptr = ptr >>> 0;
    return getUint32ArrayMemory0().subarray(ptr / 4, ptr / 4 + len);
}

function getArrayU8FromWasm0(ptr, len) {
    ptr = ptr >>> 0;
    return getUint8ArrayMemory0().subarray(ptr / 1, ptr / 1 + len);
}

let cachedDataViewMemory0 = null;
function getDataViewMemory0() {
    if (cachedDataViewMemory0 === null || cachedDataViewMemory0.buffer !== wasm.memory.buffer) {
        cachedDataViewMemory0 = new DataView(wasm.memory.buffer);
    }
    return cachedDataViewMemory0;
}

function getStringFromWasm0(ptr, len) {
    return decodeText(ptr >>> 0, len);
}

let cachedUint32ArrayMemory0 = null;
function getUint32ArrayMemory0() {
    if (cachedUint32ArrayMemory0 === null || cachedUint32ArrayMemory0.buffer !== wasm.memory.buffer) {
        cachedUint32ArrayMemory0 = new Uint32Array(wasm.memory.buffer);
    }
    return cachedUint32ArrayMemory0;
}

let cachedUint8ArrayMemory0 = null;
function getUint8ArrayMemory0() {
    if (cachedUint8ArrayMemory0 === null || cachedUint8ArrayMemory0.buffer !== wasm.memory.buffer) {
        cachedUint8ArrayMemory0 = new Uint8Array(wasm.memory.buffer);
    }
    return cachedUint8ArrayMemory0;
}

function handleError(f, args) {
    try {
        return f.apply(this, args);
    } catch (e) {
        const idx = addToExternrefTable0(e);
        wasm.__wbindgen_exn_store(idx);
    }
}

function isLikeNone(x) {
    return x === undefined || x === null;
}

function makeMutClosure(arg0, arg1, f) {
    const state = { a: arg0, b: arg1, cnt: 1 };
    const real = (...args) => {

        // First up with a closure we increment the internal reference
        // count. This ensures that the Rust closure environment won't
        // be deallocated while we're invoking it.
        state.cnt++;
        const a = state.a;
        state.a = 0;
        try {
            return f(a, state.b, ...args);
        } finally {
            state.a = a;
            real._wbg_cb_unref();
        }
    };
    real._wbg_cb_unref = () => {
        if (--state.cnt === 0) {
            wasm.__wbindgen_destroy_closure(state.a, state.b);
            state.a = 0;
            CLOSURE_DTORS.unregister(state);
        }
    };
    CLOSURE_DTORS.register(real, state, state);
    return real;
}

function passArray32ToWasm0(arg, malloc) {
    const ptr = malloc(arg.length * 4, 4) >>> 0;
    getUint32ArrayMemory0().set(arg, ptr / 4);
    WASM_VECTOR_LEN = arg.length;
    return ptr;
}

function passArray8ToWasm0(arg, malloc) {
    const ptr = malloc(arg.length * 1, 1) >>> 0;
    getUint8ArrayMemory0().set(arg, ptr / 1);
    WASM_VECTOR_LEN = arg.length;
    return ptr;
}

function passStringToWasm0(arg, malloc, realloc) {
    if (realloc === undefined) {
        const buf = cachedTextEncoder.encode(arg);
        const ptr = malloc(buf.length, 1) >>> 0;
        getUint8ArrayMemory0().subarray(ptr, ptr + buf.length).set(buf);
        WASM_VECTOR_LEN = buf.length;
        return ptr;
    }

    let len = arg.length;
    let ptr = malloc(len, 1) >>> 0;

    const mem = getUint8ArrayMemory0();

    let offset = 0;

    for (; offset < len; offset++) {
        const code = arg.charCodeAt(offset);
        if (code > 0x7F) break;
        mem[ptr + offset] = code;
    }
    if (offset !== len) {
        if (offset !== 0) {
            arg = arg.slice(offset);
        }
        ptr = realloc(ptr, len, len = offset + arg.length * 3, 1) >>> 0;
        const view = getUint8ArrayMemory0().subarray(ptr + offset, ptr + len);
        const ret = cachedTextEncoder.encodeInto(arg, view);

        offset += ret.written;
        ptr = realloc(ptr, len, offset, 1) >>> 0;
    }

    WASM_VECTOR_LEN = offset;
    return ptr;
}

function takeFromExternrefTable0(idx) {
    const value = wasm.__wbindgen_externrefs.get(idx);
    wasm.__externref_table_dealloc(idx);
    return value;
}

let cachedTextDecoder = (typeof TextDecoder !== 'undefined' ? new TextDecoder('utf-8', { ignoreBOM: true, fatal: true }) : undefined);
if (cachedTextDecoder) cachedTextDecoder.decode();

const MAX_SAFARI_DECODE_BYTES = 2146435072;
let numBytesDecoded = 0;
function decodeText(ptr, len) {
    numBytesDecoded += len;
    if (numBytesDecoded >= MAX_SAFARI_DECODE_BYTES) {
        cachedTextDecoder = new TextDecoder('utf-8', { ignoreBOM: true, fatal: true });
        cachedTextDecoder.decode();
        numBytesDecoded = len;
    }
    return cachedTextDecoder.decode(getUint8ArrayMemory0().slice(ptr, ptr + len));
}

const cachedTextEncoder = (typeof TextEncoder !== 'undefined' ? new TextEncoder() : undefined);

if (cachedTextEncoder) {
    cachedTextEncoder.encodeInto = function (arg, view) {
        const buf = cachedTextEncoder.encode(arg);
        view.set(buf);
        return {
            read: arg.length,
            written: buf.length
        };
    };
}

let WASM_VECTOR_LEN = 0;

let wasmModule, wasmInstance, wasm;
function __wbg_finalize_init(instance, module, thread_stack_size) {
    wasmInstance = instance;
    wasm = instance.exports;
    wasmModule = module;
    cachedDataViewMemory0 = null;
    cachedUint32ArrayMemory0 = null;
    cachedUint8ArrayMemory0 = null;
    if (typeof thread_stack_size !== 'undefined' && (typeof thread_stack_size !== 'number' || thread_stack_size === 0 || thread_stack_size % 65536 !== 0)) {
        throw new Error('invalid stack size');
    }

    wasm.__wbindgen_start(thread_stack_size);
    return wasm;
}

async function __wbg_load(module, imports) {
    if (typeof Response === 'function' && module instanceof Response) {
        if (!module.ok) {
            throw new Error(`failed to fetch Wasm: ${module.status} ${module.statusText} fetching '${module.url}'`);
        }

        if (typeof WebAssembly.instantiateStreaming === 'function') {
            try {
                return await WebAssembly.instantiateStreaming(module, imports);
            } catch (e) {
                const validResponse = expectedResponseType(module.type);

                if (validResponse && module.headers.get('Content-Type') !== 'application/wasm') {
                    console.warn("`WebAssembly.instantiateStreaming` failed because your server does not serve Wasm with `application/wasm` MIME type. Falling back to `WebAssembly.instantiate` which is slower. Original error:\n", e);

                } else { throw e; }
            }
        }

        const bytes = await module.arrayBuffer();
        return await WebAssembly.instantiate(bytes, imports);
    } else {
        const instance = await WebAssembly.instantiate(module, imports);

        if (instance instanceof WebAssembly.Instance) {
            return { instance, module };
        } else {
            return instance;
        }
    }

    function expectedResponseType(type) {
        switch (type) {
            case 'basic': case 'cors': case 'default': return true;
        }
        return false;
    }
}

function initSync(module, memory) {
    if (wasm !== undefined) return wasm;

    let thread_stack_size
    if (module !== undefined) {
        if (Object.getPrototypeOf(module) === Object.prototype) {
            ({module, memory, thread_stack_size} = module)
        } else {
            console.warn('using deprecated parameters for `initSync()`; pass a single object instead')
        }
    }

    const imports = __wbg_get_imports(memory);
    if (!(module instanceof WebAssembly.Module)) {
        module = new WebAssembly.Module(module);
    }
    const instance = new WebAssembly.Instance(module, imports);
    return __wbg_finalize_init(instance, module, thread_stack_size);
}

async function __wbg_init(module_or_path, memory) {
    if (wasm !== undefined) return wasm;

    let thread_stack_size
    if (module_or_path !== undefined) {
        if (Object.getPrototypeOf(module_or_path) === Object.prototype) {
            ({module_or_path, memory, thread_stack_size} = module_or_path)
        } else {
            console.warn('using deprecated parameters for the initialization function; pass a single object instead')
        }
    }

    if (module_or_path === undefined) {
        module_or_path = new URL('zkdoom_rv32i_wasm_bg.wasm', import.meta.url);
    }
    const imports = __wbg_get_imports(memory);

    if (typeof module_or_path === 'string' || (typeof Request === 'function' && module_or_path instanceof Request) || (typeof URL === 'function' && module_or_path instanceof URL)) {
        module_or_path = fetch(module_or_path);
    }

    const { instance, module } = await __wbg_load(await module_or_path, imports);

    return __wbg_finalize_init(instance, module, thread_stack_size);
}

export { initSync, __wbg_init as default };
