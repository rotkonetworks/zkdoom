// Untrusted background Prover Web Worker running Ligerito v0.9.0 + 272 B BLAKE3 WOTS+C.
// IMPORTANT: This Worker ONLY proves and signs. It NEVER verifies its own proofs!
// It sends raw serialized `FinalizedLigeritoProof` + `WotsSignature` bytes back to the Main Thread
// for independent cryptographic verification via `verify_batch_proof_independent`.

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

function proveWithMode(mode, bytes, msg) {
  if (mode === "16") {
    return getProver16().prove_frame(
      bytes,
      msg.batchNum,
      msg.prevHashHex,
      msg.endFrame,
      msg.batchGas,
      msg.totalGas
    );
  }
  if (mode === "24_hvzk") {
    return getProver24().prove_batch_zk(
      bytes,
      msg.batchNum,
      msg.prevHashHex,
      msg.frameCount,
      msg.startFrame,
      msg.endFrame,
      msg.batchGas,
      msg.totalGas
    );
  }
  if (mode === "20_hvzk") {
    return getProver20().prove_batch_zk(
      bytes,
      msg.batchNum,
      msg.prevHashHex,
      msg.frameCount,
      msg.startFrame,
      msg.endFrame,
      msg.batchGas,
      msg.totalGas
    );
  }
  return getProver20().prove_batch(
    bytes,
    msg.batchNum,
    msg.prevHashHex,
    msg.frameCount,
    msg.startFrame,
    msg.endFrame,
    msg.batchGas,
    msg.totalGas
  );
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
      // Lazily warm only the requested initial prover (keeps mobile/iOS RAM tiny!)
      if (msg.initialMode === "16") getProver16();
      else if (msg.initialMode === "24_hvzk") getProver24();
      else getProver20();
      self.postMessage({ type: "ready", initialMode: msg.initialMode });
      return;
    }

    if (!initialized) {
      self.postMessage({ type: "error", jobId: msg.jobId, message: "worker not initialized" });
      return;
    }

    const bytes = new Uint8Array(msg.buffer);
    const mode = msg.mode || "20";

    if (msg.type === "prove_batch" || msg.type === "prove_for_tamper") {
      const bundle = proveWithMode(mode, bytes, msg);
      const report = {
        mode,
        batch_num: bundle.batch_num,
        start_frame: bundle.start_frame,
        end_frame: bundle.end_frame,
        frame_count: bundle.frame_count,
        batch_gas: bundle.batch_gas,
        total_gas: bundle.total_gas,
        audited_claims: bundle.audited_claims,
        log_size: bundle.log_size,
        proof_bytes_len: bundle.proof_bytes_len,
        prove_ms: bundle.prove_ms,
        wots_ms: bundle.wots_ms,
        batch_hash_hex: bundle.batch_hash_hex,
        prev_hash_hex: bundle.prev_hash_hex,
        ligerito_root_hex: bundle.ligerito_root_hex,
        wots_sig_hex: bundle.wots_sig_hex,
      };
      const proofBytes = bundle.proof_bytes;
      const openedValsBytes = bundle.opened_vals_bytes;
      const wotsPkBytes = bundle.wots_pk_bytes;
      const wotsDomainBytes = bundle.wots_domain_bytes;
      const wotsSigBytes = bundle.wots_sig_bytes;
      bundle.free();

      self.postMessage(
        {
          type: msg.type === "prove_for_tamper" ? "tamper_bundle" : "proof_bundle",
          jobId: msg.jobId,
          report,
          proofBytes,
          openedValsBytes,
          wotsPkBytes,
          wotsDomainBytes,
          wotsSigBytes,
        },
        [
          proofBytes.buffer,
          openedValsBytes.buffer,
          wotsPkBytes.buffer,
          wotsDomainBytes.buffer,
          wotsSigBytes.buffer,
        ]
      );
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
        jobId: msg.jobId,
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
    self.postMessage({ type: "error", jobId: msg.jobId, message: String(e) });
  }
};
