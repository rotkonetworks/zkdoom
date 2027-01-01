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
}
if (Symbol.dispose) LigeritoVmLogicProver.prototype[Symbol.dispose] = LigeritoVmLogicProver.prototype.free;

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
        __wbg_Window_4826de6dc685a78e: function(arg0) {
            const ret = arg0.Window;
            return ret;
        },
        __wbg_WorkerGlobalScope_8b38f06124ea34df: function(arg0) {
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
        __wbg___wbindgen_string_get_0380ccaa2f57f0d9: function(arg0, arg1) {
            const obj = arg1;
            const ret = typeof(obj) === 'string' ? obj : undefined;
            var ptr1 = isLikeNone(ret) ? 0 : passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            var len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32(arg0 + 4 * 1, len1, true);
            getDataViewMemory0().setInt32(arg0 + 4 * 0, ptr1, true);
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
        __wbg_beginComputePass_d319df000ff35c59: function(arg0, arg1) {
            const ret = arg0.beginComputePass(arg1);
            return ret;
        },
        __wbg_beginRenderPass_9626dca71d2ae1ac: function(arg0, arg1) {
            const ret = arg0.beginRenderPass(arg1);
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
        __wbg_clearBuffer_37b257a482c9cebe: function(arg0, arg1, arg2, arg3) {
            arg0.clearBuffer(arg1, arg2, arg3);
        },
        __wbg_clearBuffer_7cf11127ecf8378b: function(arg0, arg1, arg2) {
            arg0.clearBuffer(arg1, arg2);
        },
        __wbg_configure_6e71a9640e3973e3: function(arg0, arg1) {
            arg0.configure(arg1);
        },
        __wbg_copyBufferToBuffer_54083aa13ccfdf51: function(arg0, arg1, arg2, arg3, arg4, arg5) {
            arg0.copyBufferToBuffer(arg1, arg2, arg3, arg4, arg5);
        },
        __wbg_copyBufferToTexture_2f41b115494e0e3c: function(arg0, arg1, arg2, arg3) {
            arg0.copyBufferToTexture(arg1, arg2, arg3);
        },
        __wbg_copyExternalImageToTexture_ab34dd5dfd7c6e4c: function(arg0, arg1, arg2, arg3) {
            arg0.copyExternalImageToTexture(arg1, arg2, arg3);
        },
        __wbg_copyTextureToBuffer_63a2fea47ec5ca70: function(arg0, arg1, arg2, arg3) {
            arg0.copyTextureToBuffer(arg1, arg2, arg3);
        },
        __wbg_copyTextureToTexture_d5d6a52cdb793533: function(arg0, arg1, arg2, arg3) {
            arg0.copyTextureToTexture(arg1, arg2, arg3);
        },
        __wbg_createBindGroupLayout_325e06222c562656: function(arg0, arg1) {
            const ret = arg0.createBindGroupLayout(arg1);
            return ret;
        },
        __wbg_createBindGroup_6950418662ed4fc7: function(arg0, arg1) {
            const ret = arg0.createBindGroup(arg1);
            return ret;
        },
        __wbg_createBuffer_2800d8992e808725: function(arg0, arg1) {
            const ret = arg0.createBuffer(arg1);
            return ret;
        },
        __wbg_createCommandEncoder_02de2e4f29274ccb: function(arg0, arg1) {
            const ret = arg0.createCommandEncoder(arg1);
            return ret;
        },
        __wbg_createComputePipeline_86e7ef974737f649: function(arg0, arg1) {
            const ret = arg0.createComputePipeline(arg1);
            return ret;
        },
        __wbg_createPipelineLayout_1463d3f115498e26: function(arg0, arg1) {
            const ret = arg0.createPipelineLayout(arg1);
            return ret;
        },
        __wbg_createQuerySet_ca4fcb2a89b2ffa7: function(arg0, arg1) {
            const ret = arg0.createQuerySet(arg1);
            return ret;
        },
        __wbg_createRenderBundleEncoder_fa9b41d318d1003e: function(arg0, arg1) {
            const ret = arg0.createRenderBundleEncoder(arg1);
            return ret;
        },
        __wbg_createRenderPipeline_fb5527b97b1bf281: function(arg0, arg1) {
            const ret = arg0.createRenderPipeline(arg1);
            return ret;
        },
        __wbg_createSampler_ceaa520fd5c5b097: function(arg0, arg1) {
            const ret = arg0.createSampler(arg1);
            return ret;
        },
        __wbg_createShaderModule_78f1dfca66a3bc84: function(arg0, arg1) {
            const ret = arg0.createShaderModule(arg1);
            return ret;
        },
        __wbg_createTexture_e3f915f0857f7aa5: function(arg0, arg1) {
            const ret = arg0.createTexture(arg1);
            return ret;
        },
        __wbg_createView_1552f801507d195f: function(arg0, arg1) {
            const ret = arg0.createView(arg1);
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
        __wbg_destroy_326ff7c333e93983: function(arg0) {
            arg0.destroy();
        },
        __wbg_destroy_8d8834f6921e3011: function(arg0) {
            arg0.destroy();
        },
        __wbg_destroy_912f88f4af8749b5: function(arg0) {
            arg0.destroy();
        },
        __wbg_dispatchWorkgroupsIndirect_ef6bc658d1693627: function(arg0, arg1, arg2) {
            arg0.dispatchWorkgroupsIndirect(arg1, arg2);
        },
        __wbg_dispatchWorkgroups_61749c845f263b1b: function(arg0, arg1, arg2, arg3) {
            arg0.dispatchWorkgroups(arg1 >>> 0, arg2 >>> 0, arg3 >>> 0);
        },
        __wbg_document_9854e03c05fc8834: function(arg0) {
            const ret = arg0.document;
            return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
        },
        __wbg_drawIndexedIndirect_46d92ced872d6225: function(arg0, arg1, arg2) {
            arg0.drawIndexedIndirect(arg1, arg2);
        },
        __wbg_drawIndexedIndirect_704613509c572c9b: function(arg0, arg1, arg2) {
            arg0.drawIndexedIndirect(arg1, arg2);
        },
        __wbg_drawIndexed_f3cf21dad3761daf: function(arg0, arg1, arg2, arg3, arg4, arg5) {
            arg0.drawIndexed(arg1 >>> 0, arg2 >>> 0, arg3 >>> 0, arg4, arg5 >>> 0);
        },
        __wbg_drawIndexed_fd8751bd851b98f6: function(arg0, arg1, arg2, arg3, arg4, arg5) {
            arg0.drawIndexed(arg1 >>> 0, arg2 >>> 0, arg3 >>> 0, arg4, arg5 >>> 0);
        },
        __wbg_drawIndirect_4648923b5c3a62f3: function(arg0, arg1, arg2) {
            arg0.drawIndirect(arg1, arg2);
        },
        __wbg_drawIndirect_956cb7ecab3f16cc: function(arg0, arg1, arg2) {
            arg0.drawIndirect(arg1, arg2);
        },
        __wbg_draw_d074ff7953e205b6: function(arg0, arg1, arg2, arg3, arg4) {
            arg0.draw(arg1 >>> 0, arg2 >>> 0, arg3 >>> 0, arg4 >>> 0);
        },
        __wbg_draw_d802068e48a92da8: function(arg0, arg1, arg2, arg3, arg4) {
            arg0.draw(arg1 >>> 0, arg2 >>> 0, arg3 >>> 0, arg4 >>> 0);
        },
        __wbg_end_010c73cc9ea83929: function(arg0) {
            arg0.end();
        },
        __wbg_end_58ff87e41ffd623e: function(arg0) {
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
        __wbg_error_f617cf885723ab9a: function(arg0) {
            const ret = arg0.error;
            return ret;
        },
        __wbg_executeBundles_482ce9b46e0c2d2d: function(arg0, arg1) {
            arg0.executeBundles(arg1);
        },
        __wbg_features_03e9e972f4fc0381: function(arg0) {
            const ret = arg0.features;
            return ret;
        },
        __wbg_features_7372f297c9ce5d88: function(arg0) {
            const ret = arg0.features;
            return ret;
        },
        __wbg_finish_47376b623ccfc3ad: function(arg0, arg1) {
            const ret = arg0.finish(arg1);
            return ret;
        },
        __wbg_finish_5273dda2b06e066c: function(arg0, arg1) {
            const ret = arg0.finish(arg1);
            return ret;
        },
        __wbg_finish_b5c96c0dbd283361: function(arg0) {
            const ret = arg0.finish();
            return ret;
        },
        __wbg_finish_d25194e256d38eb5: function(arg0) {
            const ret = arg0.finish();
            return ret;
        },
        __wbg_getBindGroupLayout_109c3bc088d9eef8: function(arg0, arg1) {
            const ret = arg0.getBindGroupLayout(arg1 >>> 0);
            return ret;
        },
        __wbg_getBindGroupLayout_8127da82d1305265: function(arg0, arg1) {
            const ret = arg0.getBindGroupLayout(arg1 >>> 0);
            return ret;
        },
        __wbg_getContext_635e36719cad2623: function() { return handleError(function (arg0, arg1, arg2) {
            const ret = arg0.getContext(getStringFromWasm0(arg1, arg2));
            return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
        }, arguments); },
        __wbg_getContext_e567868594d2e0c6: function() { return handleError(function (arg0, arg1, arg2) {
            const ret = arg0.getContext(getStringFromWasm0(arg1, arg2));
            return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
        }, arguments); },
        __wbg_getCurrentTexture_86217983a38f2e85: function(arg0) {
            const ret = arg0.getCurrentTexture();
            return ret;
        },
        __wbg_getMappedRange_1d21a07781078b5c: function(arg0, arg1, arg2) {
            const ret = arg0.getMappedRange(arg1, arg2);
            return ret;
        },
        __wbg_getPreferredCanvasFormat_28c07d9efd0d5536: function(arg0) {
            const ret = arg0.getPreferredCanvasFormat();
            return (__wbindgen_enum_GpuTextureFormat.indexOf(ret) + 1 || 96) - 1;
        },
        __wbg_getRandomValues_c44a50d8cfdaebeb: function() { return handleError(function (arg0, arg1) {
            arg0.getRandomValues(arg1);
        }, arguments); },
        __wbg_get_fd12a9100976c296: function(arg0, arg1) {
            const ret = arg0[arg1 >>> 0];
            return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
        },
        __wbg_gpu_d80e8bd525bd4ba8: function(arg0) {
            const ret = arg0.gpu;
            return ret;
        },
        __wbg_has_f1a2e53cd2b230bb: function(arg0, arg1, arg2) {
            const ret = arg0.has(getStringFromWasm0(arg1, arg2));
            return ret;
        },
        __wbg_instanceof_GpuAdapter_756c7c5930793c56: function(arg0) {
            let result;
            try {
                result = arg0 instanceof GPUAdapter;
            } catch (_) {
                result = false;
            }
            const ret = result;
            return ret;
        },
        __wbg_instanceof_GpuCanvasContext_97084852a24cda42: function(arg0) {
            let result;
            try {
                result = arg0 instanceof GPUCanvasContext;
            } catch (_) {
                result = false;
            }
            const ret = result;
            return ret;
        },
        __wbg_instanceof_GpuDeviceLostInfo_23dc505e0f4c6916: function(arg0) {
            let result;
            try {
                result = arg0 instanceof GPUDeviceLostInfo;
            } catch (_) {
                result = false;
            }
            const ret = result;
            return ret;
        },
        __wbg_instanceof_GpuOutOfMemoryError_a10b029451767dba: function(arg0) {
            let result;
            try {
                result = arg0 instanceof GPUOutOfMemoryError;
            } catch (_) {
                result = false;
            }
            const ret = result;
            return ret;
        },
        __wbg_instanceof_GpuValidationError_2d9aaa1f6d534392: function(arg0) {
            let result;
            try {
                result = arg0 instanceof GPUValidationError;
            } catch (_) {
                result = false;
            }
            const ret = result;
            return ret;
        },
        __wbg_instanceof_Object_67a83cdc00c5d141: function(arg0) {
            let result;
            try {
                result = arg0 instanceof Object;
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
        __wbg_label_9dcdd9f98958290b: function(arg0, arg1) {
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
        __wbg_limits_7b27ae8ed804308f: function(arg0) {
            const ret = arg0.limits;
            return ret;
        },
        __wbg_limits_a93eb0deb0a91c85: function(arg0) {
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
        __wbg_lost_7a42a99b8fce6015: function(arg0) {
            const ret = arg0.lost;
            return ret;
        },
        __wbg_mapAsync_5f6365c5e7b25039: function(arg0, arg1, arg2, arg3) {
            const ret = arg0.mapAsync(arg1 >>> 0, arg2, arg3);
            return ret;
        },
        __wbg_maxBindGroups_9d47224ed34d55ca: function(arg0) {
            const ret = arg0.maxBindGroups;
            return ret;
        },
        __wbg_maxBindingsPerBindGroup_0a6b94af0d5ad56e: function(arg0) {
            const ret = arg0.maxBindingsPerBindGroup;
            return ret;
        },
        __wbg_maxBufferSize_2dbf89ce0d1600b2: function(arg0) {
            const ret = arg0.maxBufferSize;
            return ret;
        },
        __wbg_maxColorAttachmentBytesPerSample_02271f3d221491c0: function(arg0) {
            const ret = arg0.maxColorAttachmentBytesPerSample;
            return ret;
        },
        __wbg_maxColorAttachments_9071248ced72fd33: function(arg0) {
            const ret = arg0.maxColorAttachments;
            return ret;
        },
        __wbg_maxComputeInvocationsPerWorkgroup_5bb9876b3b7942b4: function(arg0) {
            const ret = arg0.maxComputeInvocationsPerWorkgroup;
            return ret;
        },
        __wbg_maxComputeWorkgroupSizeX_660bf742859e09e2: function(arg0) {
            const ret = arg0.maxComputeWorkgroupSizeX;
            return ret;
        },
        __wbg_maxComputeWorkgroupSizeY_43fdb06f9b396f89: function(arg0) {
            const ret = arg0.maxComputeWorkgroupSizeY;
            return ret;
        },
        __wbg_maxComputeWorkgroupSizeZ_2d9b6e7006222a13: function(arg0) {
            const ret = arg0.maxComputeWorkgroupSizeZ;
            return ret;
        },
        __wbg_maxComputeWorkgroupStorageSize_f19d9f1c077a8374: function(arg0) {
            const ret = arg0.maxComputeWorkgroupStorageSize;
            return ret;
        },
        __wbg_maxComputeWorkgroupsPerDimension_139d2a325187cb44: function(arg0) {
            const ret = arg0.maxComputeWorkgroupsPerDimension;
            return ret;
        },
        __wbg_maxDynamicStorageBuffersPerPipelineLayout_99faf9f0a613dded: function(arg0) {
            const ret = arg0.maxDynamicStorageBuffersPerPipelineLayout;
            return ret;
        },
        __wbg_maxDynamicUniformBuffersPerPipelineLayout_66cd945561e2f169: function(arg0) {
            const ret = arg0.maxDynamicUniformBuffersPerPipelineLayout;
            return ret;
        },
        __wbg_maxInterStageShaderComponents_8790c8053bd90b1d: function(arg0) {
            const ret = arg0.maxInterStageShaderComponents;
            return ret;
        },
        __wbg_maxSampledTexturesPerShaderStage_089216ded99dfb40: function(arg0) {
            const ret = arg0.maxSampledTexturesPerShaderStage;
            return ret;
        },
        __wbg_maxSamplersPerShaderStage_41af2d97ab1e7a95: function(arg0) {
            const ret = arg0.maxSamplersPerShaderStage;
            return ret;
        },
        __wbg_maxStorageBufferBindingSize_06a37b936c0545b2: function(arg0) {
            const ret = arg0.maxStorageBufferBindingSize;
            return ret;
        },
        __wbg_maxStorageBuffersPerShaderStage_0ca5012237bc1ab8: function(arg0) {
            const ret = arg0.maxStorageBuffersPerShaderStage;
            return ret;
        },
        __wbg_maxStorageTexturesPerShaderStage_edf9f7e84f6cd0cb: function(arg0) {
            const ret = arg0.maxStorageTexturesPerShaderStage;
            return ret;
        },
        __wbg_maxTextureArrayLayers_2db698ce41f88a3c: function(arg0) {
            const ret = arg0.maxTextureArrayLayers;
            return ret;
        },
        __wbg_maxTextureDimension1D_a1b9fa937eb23aae: function(arg0) {
            const ret = arg0.maxTextureDimension1D;
            return ret;
        },
        __wbg_maxTextureDimension2D_dfd3b6073a25f3e8: function(arg0) {
            const ret = arg0.maxTextureDimension2D;
            return ret;
        },
        __wbg_maxTextureDimension3D_88d5567f1b02f259: function(arg0) {
            const ret = arg0.maxTextureDimension3D;
            return ret;
        },
        __wbg_maxUniformBufferBindingSize_4cefee07ce14ddce: function(arg0) {
            const ret = arg0.maxUniformBufferBindingSize;
            return ret;
        },
        __wbg_maxUniformBuffersPerShaderStage_1c67b1b249ec615a: function(arg0) {
            const ret = arg0.maxUniformBuffersPerShaderStage;
            return ret;
        },
        __wbg_maxVertexAttributes_d87e12ad9c7df794: function(arg0) {
            const ret = arg0.maxVertexAttributes;
            return ret;
        },
        __wbg_maxVertexBufferArrayStride_10724ff39058f023: function(arg0) {
            const ret = arg0.maxVertexBufferArrayStride;
            return ret;
        },
        __wbg_maxVertexBuffers_575dcefaafddda96: function(arg0) {
            const ret = arg0.maxVertexBuffers;
            return ret;
        },
        __wbg_message_0f0738bd8fc62cf3: function(arg0, arg1) {
            const ret = arg1.message;
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32(arg0 + 4 * 1, len1, true);
            getDataViewMemory0().setInt32(arg0 + 4 * 0, ptr1, true);
        },
        __wbg_message_403a148c1f7dbe1c: function(arg0, arg1) {
            const ret = arg1.message;
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32(arg0 + 4 * 1, len1, true);
            getDataViewMemory0().setInt32(arg0 + 4 * 0, ptr1, true);
        },
        __wbg_minStorageBufferOffsetAlignment_c25e683e8e3d11c2: function(arg0) {
            const ret = arg0.minStorageBufferOffsetAlignment;
            return ret;
        },
        __wbg_minUniformBufferOffsetAlignment_b2342d1fe6ae40a6: function(arg0) {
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
        __wbg_popErrorScope_17fe83373fbcdf57: function(arg0) {
            const ret = arg0.popErrorScope();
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
        __wbg_pushErrorScope_cee3368e8cfdbcd7: function(arg0, arg1) {
            arg0.pushErrorScope(__wbindgen_enum_GpuErrorFilter[arg1]);
        },
        __wbg_push_2baf45db356cf468: function(arg0, arg1) {
            const ret = arg0.push(arg1);
            return ret;
        },
        __wbg_querySelectorAll_6aebfe3df1fb2014: function() { return handleError(function (arg0, arg1, arg2) {
            const ret = arg0.querySelectorAll(getStringFromWasm0(arg1, arg2));
            return ret;
        }, arguments); },
        __wbg_queueMicrotask_9833f9a49df95a49: function(arg0) {
            const ret = arg0.queueMicrotask;
            return ret;
        },
        __wbg_queueMicrotask_a72f977e97f23c5f: function(arg0) {
            queueMicrotask(arg0);
        },
        __wbg_queue_6c38b51b5c1a8e25: function(arg0) {
            const ret = arg0.queue;
            return ret;
        },
        __wbg_randomFillSync_6c25eac9869eb53c: function() { return handleError(function (arg0, arg1) {
            arg0.randomFillSync(arg1);
        }, arguments); },
        __wbg_reason_1accd231be72a82c: function(arg0) {
            const ret = arg0.reason;
            return (__wbindgen_enum_GpuDeviceLostReason.indexOf(ret) + 1 || 3) - 1;
        },
        __wbg_requestAdapter_a525195f353e3e91: function(arg0, arg1) {
            const ret = arg0.requestAdapter(arg1);
            return ret;
        },
        __wbg_requestDevice_de819cc45484b72f: function(arg0, arg1) {
            const ret = arg0.requestDevice(arg1);
            return ret;
        },
        __wbg_require_b4edbdcf3e2a1ef0: function() { return handleError(function () {
            const ret = module.require;
            return ret;
        }, arguments); },
        __wbg_resolveQuerySet_645f3c0bd853faf8: function(arg0, arg1, arg2, arg3, arg4, arg5) {
            arg0.resolveQuerySet(arg1, arg2 >>> 0, arg3 >>> 0, arg4, arg5 >>> 0);
        },
        __wbg_resolve_0076e10020304ede: function(arg0) {
            const ret = Promise.resolve(arg0);
            return ret;
        },
        __wbg_setBindGroup_173204f2c6368121: function(arg0, arg1, arg2, arg3, arg4, arg5, arg6) {
            arg0.setBindGroup(arg1 >>> 0, arg2, getArrayU32FromWasm0(arg3, arg4), arg5, arg6 >>> 0);
        },
        __wbg_setBindGroup_2e4ad64dde21d63b: function(arg0, arg1, arg2, arg3, arg4, arg5, arg6) {
            arg0.setBindGroup(arg1 >>> 0, arg2, getArrayU32FromWasm0(arg3, arg4), arg5, arg6 >>> 0);
        },
        __wbg_setBindGroup_99ceaaae485fc1c0: function(arg0, arg1, arg2, arg3, arg4, arg5, arg6) {
            arg0.setBindGroup(arg1 >>> 0, arg2, getArrayU32FromWasm0(arg3, arg4), arg5, arg6 >>> 0);
        },
        __wbg_setBindGroup_9e1e6c6245b37ba5: function(arg0, arg1, arg2) {
            arg0.setBindGroup(arg1 >>> 0, arg2);
        },
        __wbg_setBindGroup_df7e810c4ea57b8a: function(arg0, arg1, arg2) {
            arg0.setBindGroup(arg1 >>> 0, arg2);
        },
        __wbg_setBindGroup_ef16e94180da850e: function(arg0, arg1, arg2) {
            arg0.setBindGroup(arg1 >>> 0, arg2);
        },
        __wbg_setBlendConstant_9c5dbb83cac8041f: function(arg0, arg1) {
            arg0.setBlendConstant(arg1);
        },
        __wbg_setIndexBuffer_003b795df7515765: function(arg0, arg1, arg2, arg3) {
            arg0.setIndexBuffer(arg1, __wbindgen_enum_GpuIndexFormat[arg2], arg3);
        },
        __wbg_setIndexBuffer_1b00b28cf77de627: function(arg0, arg1, arg2, arg3, arg4) {
            arg0.setIndexBuffer(arg1, __wbindgen_enum_GpuIndexFormat[arg2], arg3, arg4);
        },
        __wbg_setIndexBuffer_aa31160e9f6ac23a: function(arg0, arg1, arg2, arg3) {
            arg0.setIndexBuffer(arg1, __wbindgen_enum_GpuIndexFormat[arg2], arg3);
        },
        __wbg_setIndexBuffer_b73936c4220dd2c2: function(arg0, arg1, arg2, arg3, arg4) {
            arg0.setIndexBuffer(arg1, __wbindgen_enum_GpuIndexFormat[arg2], arg3, arg4);
        },
        __wbg_setPipeline_261d5088606a6ff2: function(arg0, arg1) {
            arg0.setPipeline(arg1);
        },
        __wbg_setPipeline_500cd4a5dacc45a2: function(arg0, arg1) {
            arg0.setPipeline(arg1);
        },
        __wbg_setPipeline_5378bd10e1ea4828: function(arg0, arg1) {
            arg0.setPipeline(arg1);
        },
        __wbg_setScissorRect_1943297930f44ab7: function(arg0, arg1, arg2, arg3, arg4) {
            arg0.setScissorRect(arg1 >>> 0, arg2 >>> 0, arg3 >>> 0, arg4 >>> 0);
        },
        __wbg_setStencilReference_2fd4b8e590e52cf2: function(arg0, arg1) {
            arg0.setStencilReference(arg1 >>> 0);
        },
        __wbg_setVertexBuffer_407c7b3069f2aacf: function(arg0, arg1, arg2, arg3) {
            arg0.setVertexBuffer(arg1 >>> 0, arg2, arg3);
        },
        __wbg_setVertexBuffer_4ea910535c3ee375: function(arg0, arg1, arg2, arg3, arg4) {
            arg0.setVertexBuffer(arg1 >>> 0, arg2, arg3, arg4);
        },
        __wbg_setVertexBuffer_9c0b0be80b1850ae: function(arg0, arg1, arg2, arg3, arg4) {
            arg0.setVertexBuffer(arg1 >>> 0, arg2, arg3, arg4);
        },
        __wbg_setVertexBuffer_c587bc318da86ed1: function(arg0, arg1, arg2, arg3) {
            arg0.setVertexBuffer(arg1 >>> 0, arg2, arg3);
        },
        __wbg_setViewport_ab36a8de3986940f: function(arg0, arg1, arg2, arg3, arg4, arg5, arg6) {
            arg0.setViewport(arg1, arg2, arg3, arg4, arg5, arg6);
        },
        __wbg_set_145a351398b48c65: function() { return handleError(function (arg0, arg1, arg2) {
            const ret = Reflect.set(arg0, arg1, arg2);
            return ret;
        }, arguments); },
        __wbg_set_34d08fd992d43d61: function(arg0, arg1, arg2) {
            arg0.set(arg1, arg2 >>> 0);
        },
        __wbg_set_height_c9789c1c77eaedff: function(arg0, arg1) {
            arg0.height = arg1 >>> 0;
        },
        __wbg_set_height_fde391767df1ce27: function(arg0, arg1) {
            arg0.height = arg1 >>> 0;
        },
        __wbg_set_onmessage_6f8cd76e1fcb9e4e: function(arg0, arg1) {
            arg0.onmessage = arg1;
        },
        __wbg_set_onuncapturederror_89ceb004b91b7ef2: function(arg0, arg1) {
            arg0.onuncapturederror = arg1;
        },
        __wbg_set_width_0ca908d167690992: function(arg0, arg1) {
            arg0.width = arg1 >>> 0;
        },
        __wbg_set_width_b0e1267db4b196b5: function(arg0, arg1) {
            arg0.width = arg1 >>> 0;
        },
        __wbg_size_8dc0ed89c335d9a2: function(arg0) {
            const ret = arg0.size;
            return ret;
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
        __wbg_submit_cd452c592163f04e: function(arg0, arg1) {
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
        __wbg_unmap_185ffe998b4a0139: function(arg0) {
            arg0.unmap();
        },
        __wbg_usage_471b278fc5e76d78: function(arg0) {
            const ret = arg0.usage;
            return ret;
        },
        __wbg_valueOf_02fd4d101b7553c7: function(arg0) {
            const ret = arg0.valueOf();
            return ret;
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
        __wbg_writeBuffer_4747cd198a195bf3: function(arg0, arg1, arg2, arg3, arg4, arg5) {
            arg0.writeBuffer(arg1, arg2, arg3, arg4, arg5);
        },
        __wbg_writeTexture_56623ca6664ce174: function(arg0, arg1, arg2, arg3, arg4) {
            arg0.writeTexture(arg1, arg2, arg3, arg4);
        },
        __wbindgen_generic_0000000000000001: function(arg0, arg1) {
            // Cast intrinsic for `Closure(Closure { owned: true, function: Function { arguments: [Externref], shim_idx: 492, ret: Unit, inner_ret: Some(Unit) }, mutable: true }) -> Externref`.
            const ret = makeMutClosure(arg0, arg1, wasm_bindgen_e3c0b8c11305c2___convert__closures_____invoke___wasm_bindgen_e3c0b8c11305c2___JsValue______true_);
            return ret;
        },
        __wbindgen_generic_0000000000000002: function(arg0, arg1) {
            // Cast intrinsic for `Closure(Closure { owned: true, function: Function { arguments: [Externref], shim_idx: 744, ret: Result(Unit), inner_ret: Some(Result(Unit)) }, mutable: true }) -> Externref`.
            const ret = makeMutClosure(arg0, arg1, wasm_bindgen_e3c0b8c11305c2___convert__closures_____invoke___wasm_bindgen_e3c0b8c11305c2___JsValue__core_c07061ee534f5fd6___result__Result_____wasm_bindgen_e3c0b8c11305c2___JsError___true_);
            return ret;
        },
        __wbindgen_generic_0000000000000003: function(arg0, arg1) {
            // Cast intrinsic for `Closure(Closure { owned: true, function: Function { arguments: [Externref], shim_idx: 746, ret: Unit, inner_ret: Some(Unit) }, mutable: true }) -> Externref`.
            const ret = makeMutClosure(arg0, arg1, wasm_bindgen_e3c0b8c11305c2___convert__closures_____invoke___js_sys_555293cdc28e193b___futures__task__wait_async_polyfill__MessageEvent______true_);
            return ret;
        },
        __wbindgen_generic_0000000000000004: function(arg0, arg1) {
            // Cast intrinsic for `Closure(Closure { owned: true, function: Function { arguments: [NamedExternref("GPUUncapturedErrorEvent")], shim_idx: 492, ret: Unit, inner_ret: Some(Unit) }, mutable: true }) -> Externref`.
            const ret = makeMutClosure(arg0, arg1, wasm_bindgen_e3c0b8c11305c2___convert__closures_____invoke___wasm_bindgen_e3c0b8c11305c2___JsValue______true__118);
            return ret;
        },
        __wbindgen_generic_0000000000000005: function(arg0) {
            // Cast intrinsic for `F64 -> Externref`.
            const ret = arg0;
            return ret;
        },
        __wbindgen_generic_0000000000000006: function(arg0, arg1) {
            // Cast intrinsic for `Ref(Slice(U8)) -> NamedExternref("Uint8Array")`.
            const ret = getArrayU8FromWasm0(arg0, arg1);
            return ret;
        },
        __wbindgen_generic_0000000000000007: function(arg0, arg1) {
            // Cast intrinsic for `Ref(String) -> Externref`.
            const ret = getStringFromWasm0(arg0, arg1);
            return ret;
        },
        __wbindgen_generic_0000000000000008: function(arg0, arg1) {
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
        memory: memory || new WebAssembly.Memory({initial:22,maximum:65536,shared:true}),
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

function wasm_bindgen_e3c0b8c11305c2___convert__closures_____invoke___wasm_bindgen_e3c0b8c11305c2___JsValue______true__118(arg0, arg1, arg2) {
    wasm.wasm_bindgen_e3c0b8c11305c2___convert__closures_____invoke___wasm_bindgen_e3c0b8c11305c2___JsValue______true__118(arg0, arg1, arg2);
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


const __wbindgen_enum_GpuDeviceLostReason = ["unknown", "destroyed"];


const __wbindgen_enum_GpuErrorFilter = ["validation", "out-of-memory", "internal"];


const __wbindgen_enum_GpuIndexFormat = ["uint16", "uint32"];


const __wbindgen_enum_GpuTextureFormat = ["r8unorm", "r8snorm", "r8uint", "r8sint", "r16uint", "r16sint", "r16float", "rg8unorm", "rg8snorm", "rg8uint", "rg8sint", "r32uint", "r32sint", "r32float", "rg16uint", "rg16sint", "rg16float", "rgba8unorm", "rgba8unorm-srgb", "rgba8snorm", "rgba8uint", "rgba8sint", "bgra8unorm", "bgra8unorm-srgb", "rgb9e5ufloat", "rgb10a2uint", "rgb10a2unorm", "rg11b10ufloat", "rg32uint", "rg32sint", "rg32float", "rgba16uint", "rgba16sint", "rgba16float", "rgba32uint", "rgba32sint", "rgba32float", "stencil8", "depth16unorm", "depth24plus", "depth24plus-stencil8", "depth32float", "depth32float-stencil8", "bc1-rgba-unorm", "bc1-rgba-unorm-srgb", "bc2-rgba-unorm", "bc2-rgba-unorm-srgb", "bc3-rgba-unorm", "bc3-rgba-unorm-srgb", "bc4-r-unorm", "bc4-r-snorm", "bc5-rg-unorm", "bc5-rg-snorm", "bc6h-rgb-ufloat", "bc6h-rgb-float", "bc7-rgba-unorm", "bc7-rgba-unorm-srgb", "etc2-rgb8unorm", "etc2-rgb8unorm-srgb", "etc2-rgb8a1unorm", "etc2-rgb8a1unorm-srgb", "etc2-rgba8unorm", "etc2-rgba8unorm-srgb", "eac-r11unorm", "eac-r11snorm", "eac-rg11unorm", "eac-rg11snorm", "astc-4x4-unorm", "astc-4x4-unorm-srgb", "astc-5x4-unorm", "astc-5x4-unorm-srgb", "astc-5x5-unorm", "astc-5x5-unorm-srgb", "astc-6x5-unorm", "astc-6x5-unorm-srgb", "astc-6x6-unorm", "astc-6x6-unorm-srgb", "astc-8x5-unorm", "astc-8x5-unorm-srgb", "astc-8x6-unorm", "astc-8x6-unorm-srgb", "astc-8x8-unorm", "astc-8x8-unorm-srgb", "astc-10x5-unorm", "astc-10x5-unorm-srgb", "astc-10x6-unorm", "astc-10x6-unorm-srgb", "astc-10x8-unorm", "astc-10x8-unorm-srgb", "astc-10x10-unorm", "astc-10x10-unorm-srgb", "astc-12x10-unorm", "astc-12x10-unorm-srgb", "astc-12x12-unorm", "astc-12x12-unorm-srgb"];
const LigeritoVmDoomFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_ligeritovmdoom_free(ptr, 1));
const LigeritoVmLogicProverFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_ligeritovmlogicprover_free(ptr, 1));
const LogicProofStatsFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_logicproofstats_free(ptr, 1));
const TickStatsFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_tickstats_free(ptr, 1));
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
