// Dedicated ES-module Prover Worker for zkDOOM RV32IM (BitZ-native ligerito-vm).
// Owns its own WASM instance and wasm-bindgen-rayon thread pool so:
//   - the main UI thread (DOOM rendering, gas meter, controls) stays responsive
//   - changing the Rayon thread count simply respawns this worker (no page reload)

let prover = null;
let actualThreads = 1;
let initialized = false;
let fastGpuGkr = true;

function extractOwnedPayload(rawPayload) {
  if (!rawPayload) return null;
  if (rawPayload instanceof Uint8Array) {
    // Only transfer directly when backed by an exact standalone buffer;
    // otherwise slice so we never detach WASM linear memory.
    return (rawPayload.byteOffset === 0 && rawPayload.byteLength === rawPayload.buffer.byteLength)
      ? rawPayload
      : rawPayload.slice();
  }
  if (rawPayload instanceof ArrayBuffer) {
    return new Uint8Array(rawPayload);
  }
  if (rawPayload.buffer) {
    return new Uint8Array(
      rawPayload.buffer.slice(rawPayload.byteOffset, rawPayload.byteOffset + rawPayload.byteLength),
    );
  }
  return null;
}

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
        self.postMessage({ type: "progress", stage: `spawning ${want} CPU rayon pool...` });
        try {
          await withTimeout(mod.initThreadPool(want), 12000, `initThreadPool(${want})`);
          actualThreads = want;
        } catch (poolErr) {
          actualThreads = 1;
          self.postMessage({
            type: "warn",
            warning: `initThreadPool(${want}) failed, falling back to 1 CPU: ${String(poolErr)}`,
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
      if (msg.fastGpuGkr !== undefined) {
        fastGpuGkr = Boolean(msg.fastGpuGkr);
      }
      const hasFastGpuGkr = typeof prover.set_fast_gpu_gkr === "function";
      if (hasFastGpuGkr) {
        prover.set_fast_gpu_gkr(fastGpuGkr);
      }
      const hasAsyncVerify = typeof prover.step_and_prove_only_batch_async === "function";
      initialized = true;
      self.postMessage({
        type: "ready",
        threads: actualThreads,
        webgpu: backend === "webgpu",
        backend,
        adapter: typeof prover.webgpu_adapter === "function" ? prover.webgpu_adapter() : backend,
        adapterName: typeof prover.webgpu_adapter_name === "function" ? prover.webgpu_adapter_name() : null,
        webgpuError,
        fastGpuGkr,
        hasFastGpuGkr,
        hasAsyncVerify,
      });
      return;
    }

    if (msg.type === "set_fast_gpu_gkr") {
      fastGpuGkr = Boolean(msg.enabled);
      const supported = Boolean(prover && typeof prover.set_fast_gpu_gkr === "function");
      if (supported) {
        prover.set_fast_gpu_gkr(fastGpuGkr);
      }
      self.postMessage({
        type: "fast_gpu_gkr_set",
        enabled: fastGpuGkr,
        supported,
      });
      return;
    }

    if (msg.type === "prove") {
      if (!initialized || !prover) {
        throw new Error("prover worker not initialized");
      }
      const experimental = Boolean(msg.experimental);
      const numTics = Math.max(1, Math.min(128, Math.floor(Number(msg.numTics) || 1)));
      const logInvRate = Math.max(1, Math.min(3, Math.floor(Number(msg.logInvRate) || 1)));
      const wantAsyncVerify = Boolean(msg.asyncVerify);
      const t0 = performance.now();
      const useProveOnly = wantAsyncVerify && typeof prover.step_and_prove_only_batch_async === "function";
      if (useProveOnly) {
        const s = await prover.step_and_prove_only_batch_async(msg.inputMask >>> 0, numTics, experimental, logInvRate);
        const totalWallMs = performance.now() - t0;
        const payload = extractOwnedPayload(s.proof_payload);
        const stats = {
          ok: s.ok === undefined ? true : Boolean(s.ok),
          tics_proved: s.tics_proved || numTics,
          log_inv_rate: s.log_inv_rate || logInvRate,
          cycles: s.cycles,
          num_cycles_padded: s.num_cycles_padded,
          gas_used: s.gas_used,
          num_instrs: s.num_instrs,
          log1: s.log1,
          log2: s.log2,
          proof_bytes: s.proof_bytes || (payload ? payload.byteLength : 0),
          prove_ms: s.prove_ms,
          verify_ms: s.verify_ms || 0,
          total_wall_ms: totalWallMs,
          state_hash: s.state_hash >>> 0,
          px: s.px,
          py: s.py,
          angle: s.angle,
          ammo: s.ammo,
          kills: s.kills,
        };
        const backend = typeof prover.webgpu_adapter === "function" ? prover.webgpu_adapter() : "cpu";
        if (payload && payload.byteLength > 0) {
          self.postMessage(
            {
              type: "proved",
              reqId: msg.reqId,
              experimental,
              asyncVerify: true,
              backend,
              payload,
              stats,
            },
            [payload.buffer],
          );
        } else {
          self.postMessage({
            type: "proved",
            reqId: msg.reqId,
            experimental,
            asyncVerify: false,
            backend,
            stats,
          });
        }
        return;
      }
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
        asyncVerify: false,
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
