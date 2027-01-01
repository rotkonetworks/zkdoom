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
 * @param {number} num_threads
 * @returns {Promise<any>}
 */
export function initThreadPool(num_threads) {
    const ret = wasm.initThreadPool(num_threads);
    return ret;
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
        __wbg___wbindgen_throw_41e9ee4f547fc59a: function(arg0, arg1) {
            throw new Error(getStringFromWasm0(arg0, arg1));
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
        __wbg_now_aa4ccb83129e9e55: function() {
            const ret = Date.now();
            return ret;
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
        __wbindgen_generic_0000000000000001: function(arg0, arg1) {
            // Cast intrinsic for `Ref(String) -> Externref`.
            const ret = getStringFromWasm0(arg0, arg1);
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
        memory: memory || new WebAssembly.Memory({initial:20,maximum:65536,shared:true}),
    };
    return {
        __proto__: null,
        "./zkdoom_rv32i_wasm_bg.js": import0,
    };
}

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
const wbg_rayon_PoolBuilderFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_wbg_rayon_poolbuilder_free(ptr, 1));

function addToExternrefTable0(obj) {
    const idx = wasm.__externref_table_alloc();
    wasm.__wbindgen_externrefs.set(idx, obj);
    return idx;
}

function getArrayU8FromWasm0(ptr, len) {
    ptr = ptr >>> 0;
    return getUint8ArrayMemory0().subarray(ptr / 1, ptr / 1 + len);
}

function getStringFromWasm0(ptr, len) {
    return decodeText(ptr >>> 0, len);
}

let cachedUint8ArrayMemory0 = null;
function getUint8ArrayMemory0() {
    if (cachedUint8ArrayMemory0 === null || cachedUint8ArrayMemory0.buffer !== wasm.memory.buffer) {
        cachedUint8ArrayMemory0 = new Uint8Array(wasm.memory.buffer);
    }
    return cachedUint8ArrayMemory0;
}

function isLikeNone(x) {
    return x === undefined || x === null;
}

function passArray8ToWasm0(arg, malloc) {
    const ptr = malloc(arg.length * 1, 1) >>> 0;
    getUint8ArrayMemory0().set(arg, ptr / 1);
    WASM_VECTOR_LEN = arg.length;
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

let WASM_VECTOR_LEN = 0;

let wasmModule, wasmInstance, wasm;
function __wbg_finalize_init(instance, module, thread_stack_size) {
    wasmInstance = instance;
    wasm = instance.exports;
    wasmModule = module;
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
