// Dedicated ES-module Prover Worker for zkDOOM RV32IM (BitZ-native ligerito-vm).
// Owns its own WASM instance and wasm-bindgen-rayon thread pool so:
//   - the main UI thread (DOOM rendering, gas meter, controls) stays responsive
//   - changing the Rayon thread count simply respawns this worker (no page reload)

let prover = null;
let actualThreads = 1;
let initialized = false;

function withTimeout(promise, ms, label) {
  let timer;
  return Promise.race([
    promise.finally(() => clearTimeout(timer)),
    new Promise((_, reject) => {
      timer = setTimeout(() => reject(new Error(`${label} timeout (${Math.round(ms / 1000)}s)`)), ms);
    }),
  ]);
}

self.onmessage = async (e) => {
  const msg = e.data || {};
  try {
    if (msg.type === "init") {
      self.postMessage({ type: "progress", stage: "loading wasm module..." });
      const mod = await import(msg.wasmJsUrl);
      if (msg.wasmModule) {
        await mod.default({ module_or_path: msg.wasmModule });
      } else {
        await mod.default();
      }

      const want = Math.max(1, Math.floor(Number(msg.threads) || 1));
      if (msg.isolated && want > 1 && typeof mod.initThreadPool === "function") {
        self.postMessage({ type: "progress", stage: `spawning ${want}T rayon pool...` });
        try {
          await withTimeout(mod.initThreadPool(want), 12000, `initThreadPool(${want})`);
          actualThreads = want;
        } catch (poolErr) {
          actualThreads = 1;
          self.postMessage({
            type: "warn",
            warning: `initThreadPool(${want}) failed, falling back to 1T: ${String(poolErr)}`,
          });
        }
      } else {
        actualThreads = 1;
      }

      self.postMessage({
        type: "progress",
        stage: msg.disableWebGpu ? "initializing CPU prover..." : "initializing WebGPU adapter...",
      });
      prover = new mod.LigeritoVmLogicProver(new Uint8Array(msg.logicElfBytes));
      // WebGPU first: bind a resident prover when the build has it and the
      // browser exposes an adapter; any failure keeps the CPU fallback.
      let backend = "cpu";
      let webgpuError = null;
      if (!msg.disableWebGpu && typeof prover.init_webgpu === "function") {
        try {
          const ok = await withTimeout(prover.init_webgpu(), 8000, "init_webgpu");
          if (ok) {
            backend = "webgpu";
          } else if (typeof prover.webgpu_error === "function") {
            webgpuError = prover.webgpu_error() || "init_webgpu returned false";
          }
        } catch (gpuErr) {
          webgpuError = String(gpuErr);
        }
        if (webgpuError) {
          console.warn("[prover-worker] init_webgpu failed, CPU fallback:", webgpuError);
        }
      }
      initialized = true;
      self.postMessage({
        type: "ready",
        threads: actualThreads,
        webgpu: backend === "webgpu",
        backend,
        adapter: typeof prover.webgpu_adapter === "function" ? prover.webgpu_adapter() : backend,
        adapterName: typeof prover.webgpu_adapter_name === "function" ? prover.webgpu_adapter_name() : null,
        webgpuError,
      });
      return;
    }

    if (msg.type === "prove") {
      if (!initialized || !prover) {
        throw new Error("prover worker not initialized");
      }
      const experimental = Boolean(msg.experimental);
      const numTics = Math.max(1, Math.min(64, Math.floor(Number(msg.numTics) || 1)));
      const logInvRate = Math.max(1, Math.min(3, Math.floor(Number(msg.logInvRate) || 1)));
      const t0 = performance.now();
      // Async path prefers the resident WebGPU prover (CPU fallback inside);
      // the sync batch path is only used by pre-WebGPU builds.
      const s = typeof prover.step_and_prove_batch_async === "function"
        ? await prover.step_and_prove_batch_async(msg.inputMask >>> 0, numTics, experimental, logInvRate)
        : typeof prover.step_and_prove_batch === "function"
          ? prover.step_and_prove_batch(msg.inputMask >>> 0, numTics, experimental, logInvRate)
          : prover.step_and_prove(msg.inputMask >>> 0, false, experimental);
      const totalWallMs = performance.now() - t0;
      self.postMessage({
        type: "proved",
        reqId: msg.reqId,
        experimental,
        backend: typeof prover.webgpu_adapter === "function" ? prover.webgpu_adapter() : "cpu",
        stats: {
          ok: Boolean(s.ok),
          tics_proved: s.tics_proved || numTics,
          log_inv_rate: s.log_inv_rate || logInvRate,
          cycles: s.cycles,
          num_cycles_padded: s.num_cycles_padded,
          gas_used: s.gas_used,
          num_instrs: s.num_instrs,
          log1: s.log1,
          log2: s.log2,
          proof_bytes: s.proof_bytes,
          prove_ms: s.prove_ms,
          verify_ms: s.verify_ms,
          total_wall_ms: totalWallMs,
          state_hash: s.state_hash >>> 0,
          px: s.px,
          py: s.py,
          angle: s.angle,
          ammo: s.ammo,
          kills: s.kills,
        },
      });
      return;
    }
  } catch (err) {
    self.postMessage({
      type: "error",
      reqId: msg.reqId,
      error: String(err),
    });
  }
};
