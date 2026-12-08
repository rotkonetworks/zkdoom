// Background Web Worker running Ligerito v0.9.0 with lazy prover allocation (iOS-safe!):
// - mode "16":      2^16 (1 frame, ~3 MB RAM, mobile/iPhone default)
// - mode "20":      2^20 (16 frames, desktop default)
// - mode "20_hvzk": 2^20 True HVZK (13 frames, deg-<148 RS blinding + 8-col GF(2^128) blinding)
// - mode "24_hvzk": 2^24 True HVZK Delayed Block (64 frames, 16.7M elements)
// + Explicit HVZK Simulator & 3-vector 1-bit Tamper Test + 272 B BLAKE3 WOTS+C.

import init, { BatchProver16, BatchProver20, BatchProver24Zk } from "./pkg/zkdoom_wasm.js";

let prover16 = null;
let prover20 = null;
let prover24 = null;
let progHash = "";
let wadHash = "";
let initialized = false;

function getProver16() {
  if (!prover16) prover16 = new BatchProver16(progHash, wadHash);
  return prover16;
}
function getProver20() {
  if (!prover20) prover20 = new BatchProver20(progHash, wadHash);
  return prover20;
}
function getProver24() {
  if (!prover24) prover24 = new BatchProver24Zk(progHash, wadHash);
  return prover24;
}

function serializeBatchReport(rep, mode) {
  return {
    mode,
    batch_num: rep.batch_num,
    start_frame: rep.start_frame,
    end_frame: rep.end_frame,
    frame_count: rep.frame_count,
    verified: rep.verified,
    wots_verified: rep.wots_verified,
    batch_gas: rep.batch_gas,
    total_gas: rep.total_gas,
    audited_claims: rep.audited_claims,
    log_size: rep.log_size,
    proof_bytes: rep.proof_bytes,
    prove_ms: rep.prove_ms,
    verify_ms: rep.verify_ms,
    wots_ms: rep.wots_ms,
    batch_hash_hex: rep.batch_hash_hex,
    prev_hash_hex: rep.prev_hash_hex,
    ligerito_root_hex: rep.ligerito_root_hex,
    wots_sig_hex: rep.wots_sig_hex,
  };
}

self.onmessage = async (ev) => {
  const msg = ev.data;
  try {
    if (msg.type === "init") {
      if (!initialized) {
        await init();
        initialized = true;
      }
      progHash = msg.programHash;
      wadHash = msg.wadHash;
      // Lazily warm only the requested initial prover (keeps iOS RAM tiny!)
      if (msg.initialMode === "16") getProver16();
      else getProver20();
      self.postMessage({ type: "ready" });
      return;
    }

    if (!initialized) {
      self.postMessage({ type: "error", message: "worker not initialized" });
      return;
    }

    const bytes = new Uint8Array(msg.buffer);
    const mode = msg.mode || "20";

    if (msg.type === "prove_batch") {
      let rep;
      if (mode === "16") {
        rep = getProver16().prove_frame(bytes, msg.endFrame, msg.batchGas, msg.totalGas);
      } else if (mode === "24_hvzk") {
        rep = getProver24().prove_batch_zk(
          bytes,
          msg.frameCount,
          msg.startFrame,
          msg.endFrame,
          msg.batchGas,
          msg.totalGas
        );
      } else if (mode === "20_hvzk") {
        rep = getProver20().prove_batch_zk(
          bytes,
          msg.frameCount,
          msg.startFrame,
          msg.endFrame,
          msg.batchGas,
          msg.totalGas
        );
      } else {
        rep = getProver20().prove_batch(
          bytes,
          msg.frameCount,
          msg.startFrame,
          msg.endFrame,
          msg.batchGas,
          msg.totalGas
        );
      }
      const report = serializeBatchReport(rep, mode);
      rep.free();
      self.postMessage({ type: "proof_result", report });
    } else if (msg.type === "tamper_test") {
      const tr =
        mode === "16"
          ? getProver16().run_tamper_test(bytes, msg.endFrame, msg.batchGas, msg.totalGas)
          : getProver20().run_tamper_test(
              bytes,
              msg.frameCount,
              msg.startFrame,
              msg.endFrame,
              msg.batchGas,
              msg.totalGas
            );
      self.postMessage({
        type: "tamper_result",
        report: {
          honest_ok: tr.honest_ok,
          pixel_flip_rejected: tr.pixel_flip_rejected,
          statement_flip_rejected: tr.statement_flip_rejected,
          wots_flip_rejected: tr.wots_flip_rejected,
          elapsed_ms: tr.elapsed_ms,
        },
      });
      tr.free();
    } else if (msg.type === "zk_sim") {
      const sim =
        mode === "16"
          ? getProver16().run_zk_simulator_check(bytes, msg.endFrame, msg.batchGas, msg.totalGas)
          : getProver20().run_zk_simulator_check(
              bytes,
              msg.frameCount,
              msg.startFrame,
              msg.endFrame,
              msg.batchGas,
              msg.totalGas
            );
      self.postMessage({
        type: "zk_sim_result",
        report: {
          log_size: sim.log_size,
          real_verified: sim.real_verified,
          sim_verified: sim.sim_verified,
          roots_distinct: sim.roots_distinct,
          real_row_ones_ratio: sim.real_row_ones_ratio,
          sim_row_ones_ratio: sim.sim_row_ones_ratio,
          real_yr_ones_ratio: sim.real_yr_ones_ratio,
          sim_yr_ones_ratio: sim.sim_yr_ones_ratio,
          blinding_overhead_pct: sim.blinding_overhead_pct,
          elapsed_ms: sim.elapsed_ms,
        },
      });
      sim.free();
    }
  } catch (e) {
    self.postMessage({ type: "error", message: String(e) });
  }
};
