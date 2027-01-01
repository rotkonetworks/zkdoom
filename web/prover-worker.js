// Untrusted Prover Worker implementing the remote half of Service<ProveReq, RawProofBundle>.
// Uses the single polymorphic `DoomProver` facade (lazy RS table init per scheme, iOS-safe).
// Never verifies its own proofs — transfers raw serialized proof + WOTS+C bytes back to Main Thread.

import init, { DoomProver } from "./pkg/zkdoom_wasm.js";

let prover = null;
let wasmReady = false;

self.onmessage = async (ev) => {
  const msg = ev.data;
  try {
    if (msg.type === "init") {
      if (!wasmReady) {
        await init();
        wasmReady = true;
      }
      if (prover) prover.free();
      prover = new DoomProver(msg.programHash, msg.wadHash);
      let webgpu = false;
      let adapter = "cpu";
      if (!msg.disableWebGpu && typeof prover.init_webgpu === "function") {
        try {
          webgpu = await prover.init_webgpu();
          adapter = prover.webgpu_adapter();
        } catch (_err) {
          webgpu = false;
          adapter = "cpu";
        }
      }
      prover.warm(msg.initialMode || "20");
      self.postMessage({ type: "ready", initialMode: msg.initialMode, webgpu, adapter });
      return;
    }

    if (!prover) {
      self.postMessage({ type: "rpc_err", id: msg.id, message: "worker not initialized" });
      return;
    }

    const bytes = new Uint8Array(msg.buffer);
    const mode = msg.mode || "20";

    if (msg.type === "prove") {
      const bundle =
        typeof prover.prove_async === "function"
          ? await prover.prove_async(
              mode,
              bytes,
              msg.batchNum,
              msg.prevHashHex,
              msg.frameCount,
              msg.startFrame,
              msg.endFrame,
              msg.batchGas,
              msg.totalGas
            )
          : prover.prove(
              mode,
              bytes,
              msg.batchNum,
              msg.prevHashHex,
              msg.frameCount,
              msg.startFrame,
              msg.endFrame,
              msg.batchGas,
              msg.totalGas
            );
      const report = {
        mode,
        backend: bundle.backend,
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
          type: "rpc_ok",
          id: msg.id,
          payload: { report, proofBytes, openedValsBytes, wotsPkBytes, wotsDomainBytes, wotsSigBytes },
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
      const sim = prover.simulate_hvzk(
        mode,
        bytes,
        msg.frameCount,
        msg.startFrame,
        msg.endFrame,
        msg.batchGas,
        msg.totalGas
      );
      const payload = {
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
      };
      sim.free();
      self.postMessage({ type: "rpc_ok", id: msg.id, payload });
    }
  } catch (e) {
    self.postMessage({ type: "rpc_err", id: msg.id, message: String(e) });
  }
};
