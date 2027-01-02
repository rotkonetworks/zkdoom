// Dedicated ES-module Prover Worker for zkDOOM RV32IM (BitZ-native ligerito-vm).
// Owns its own WASM instance and wasm-bindgen-rayon thread pool so:
//   - the main UI thread (DOOM rendering, gas meter, controls) stays responsive
//   - changing the Rayon thread count simply respawns this worker (no page reload)
//   - continuous proving pipelines directly in-worker and transfers proof payloads
//     zero-copy over a dedicated MessageChannel to the verifier worker

let prover = null;
let actualThreads = 1;
let initialized = false;
let fastGpuGkr = true;

// Direct zero-copy channel to rv32i-verifier-worker.js
let verifierPort = null;
let verifierPortGen = 0;
let directVerifySeq = 0;
let inFlightDirectVerifies = 0;
const MAX_INFLIGHT_VERIFIES = 4;

// In-worker continuous proving pipeline state
let pipelineActive = false;
let pipelineRunning = false;
let pipelineSeq = 0;
let pipelineBackoffTimer = null;
let pipelineCfg = {
  inputMask: 1,
  numTics: 19,
  experimental: false,
  logInvRate: 1,
  asyncVerify: true,
};

// Zero-delay macrotask scheduler (avoids browser 4ms nested setTimeout clamp)
// so queued control messages (pipeline_update / pipeline_stop / set_fast_gpu_gkr)
// are processed between consecutive batches with sub-millisecond overhead.
const yieldChannel = new MessageChannel();
let yieldScheduled = false;
yieldChannel.port1.onmessage = () => {
  yieldScheduled = false;
  runPipelineStep();
};

function schedulePipelineStep() {
  if (!pipelineActive || pipelineRunning || yieldScheduled || pipelineBackoffTimer !== null) {
    return;
  }
  if (!initialized || !prover) return;
  if (pipelineCfg.asyncVerify && verifierPort && inFlightDirectVerifies >= MAX_INFLIGHT_VERIFIES) {
    return;
  }
  yieldScheduled = true;
  yieldChannel.port2.postMessage(null);
}

function clearPipelineBackoff() {
  if (pipelineBackoffTimer !== null) {
    clearTimeout(pipelineBackoffTimer);
    pipelineBackoffTimer = null;
  }
}

function detachVerifierPort() {
  if (verifierPort) {
    try {
      verifierPort.onmessage = null;
      verifierPort.close();
    } catch (_) {}
    verifierPort = null;
  }
  verifierPortGen = 0;
  inFlightDirectVerifies = 0;
}

function attachVerifierPort(port, gen) {
  detachVerifierPort();
  if (!port) return;
  verifierPort = port;
  verifierPortGen = Number(gen) || 0;
  inFlightDirectVerifies = 0;
  verifierPort.onmessage = (ev) => {
    const m = ev.data || {};
    if (m.type === "verify_ack") {
      inFlightDirectVerifies = Math.max(0, inFlightDirectVerifies - 1);
      schedulePipelineStep();
    }
  };
  if (typeof verifierPort.start === "function") {
    verifierPort.start();
  }
  schedulePipelineStep();
}

function extractOwnedPayload(rawPayload) {
  if (!rawPayload) return null;
  if (rawPayload instanceof Uint8Array) {
    // Only transfer directly when backed by an exact standalone non-shared ArrayBuffer;
    // otherwise slice so we never detach WASM linear memory or fail on SharedArrayBuffer.
    return (
      rawPayload.buffer instanceof ArrayBuffer &&
      rawPayload.byteOffset === 0 &&
      rawPayload.byteLength === rawPayload.buffer.byteLength
    )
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

async function executeProveBatch(opts, isPipeline) {
  if (!initialized || !prover) {
    throw new Error("prover worker not initialized");
  }
  const experimental = Boolean(opts.experimental);
  const numTics = Math.max(1, Math.min(128, Math.floor(Number(opts.numTics) || 1)));
  const logInvRate = Math.max(1, Math.min(3, Math.floor(Number(opts.logInvRate) || 1)));
  const inputMask = (opts.inputMask >>> 0);
  const wantAsyncVerify = Boolean(opts.asyncVerify);
  const t0 = performance.now();
  const useProveOnly = wantAsyncVerify && typeof prover.step_and_prove_only_batch_async === "function";

  if (useProveOnly) {
    const s = await prover.step_and_prove_only_batch_async(inputMask, numTics, experimental, logInvRate);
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
      // Fast path: transfer proof payload zero-copy directly to the verifier worker
      // over the dedicated MessagePort, bypassing the main UI thread completely.
      if (verifierPort) {
        const verifyReqId = `p:${verifierPortGen}:${++directVerifySeq}`;
        const verifyGen = verifierPortGen;
        inFlightDirectVerifies++;
        verifierPort.postMessage(
          {
            type: "verify",
            reqId: verifyReqId,
            gen: verifyGen,
            expectedStateHash: stats.state_hash,
            tics: stats.tics_proved,
            payload,
          },
          [payload.buffer],
        );
        self.postMessage({
          type: "proved",
          reqId: opts.reqId,
          pipeline: isPipeline,
          experimental,
          asyncVerify: true,
          directVerify: true,
          verifyReqId,
          verifyGen,
          backend,
          stats,
        });
        return;
      }
      self.postMessage(
        {
          type: "proved",
          reqId: opts.reqId,
          pipeline: isPipeline,
          experimental,
          asyncVerify: true,
          directVerify: false,
          backend,
          payload,
          stats,
        },
        [payload.buffer],
      );
    } else {
      self.postMessage({
        type: "proved",
        reqId: opts.reqId,
        pipeline: isPipeline,
        experimental,
        asyncVerify: false,
        directVerify: false,
        backend,
        stats,
      });
    }
    return;
  }

  // Async path prefers the resident WebGPU prover (CPU fallback inside);
  // the sync batch path is only used by pre-WebGPU builds.
  const s = typeof prover.step_and_prove_batch_async === "function"
    ? await prover.step_and_prove_batch_async(inputMask, numTics, experimental, logInvRate)
    : typeof prover.step_and_prove_batch === "function"
      ? prover.step_and_prove_batch(inputMask, numTics, experimental, logInvRate)
      : prover.step_and_prove(inputMask, false, experimental);
  const totalWallMs = performance.now() - t0;
  self.postMessage({
    type: "proved",
    reqId: opts.reqId,
    pipeline: isPipeline,
    experimental,
    asyncVerify: false,
    directVerify: false,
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
}

async function runPipelineStep() {
  if (!pipelineActive || pipelineRunning || !initialized || !prover) return;
  if (pipelineCfg.asyncVerify && verifierPort && inFlightDirectVerifies >= MAX_INFLIGHT_VERIFIES) {
    return;
  }
  pipelineRunning = true;
  const seq = ++pipelineSeq;
  self.postMessage({ type: "prove_started", pipeline: true, seq });
  try {
    await executeProveBatch(
      {
        reqId: null,
        inputMask: pipelineCfg.inputMask,
        numTics: pipelineCfg.numTics,
        experimental: pipelineCfg.experimental,
        logInvRate: pipelineCfg.logInvRate,
        asyncVerify: pipelineCfg.asyncVerify,
      },
      true,
    );
  } catch (err) {
    self.postMessage({
      type: "error",
      reqId: null,
      pipeline: true,
      error: String(err),
    });
    pipelineRunning = false;
    if (pipelineActive) {
      clearPipelineBackoff();
      pipelineBackoffTimer = setTimeout(() => {
        pipelineBackoffTimer = null;
        schedulePipelineStep();
      }, 500);
    }
    return;
  }
  pipelineRunning = false;
  if (pipelineActive) {
    schedulePipelineStep();
  }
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
      const elfView = msg.logicElfBytes instanceof Uint8Array
        ? msg.logicElfBytes
        : new Uint8Array(msg.logicElfBytes);
      prover = new mod.LigeritoVmLogicProver(elfView);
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

    if (msg.type === "attach_verifier_port") {
      attachVerifierPort(msg.port, msg.gen);
      return;
    }

    if (msg.type === "detach_verifier_port") {
      detachVerifierPort();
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

    if (msg.type === "pipeline_start") {
      clearPipelineBackoff();
      if (msg.inputMask !== undefined) pipelineCfg.inputMask = msg.inputMask >>> 0;
      if (msg.numTics !== undefined) pipelineCfg.numTics = Math.max(1, Math.min(128, Math.floor(Number(msg.numTics) || 1)));
      if (msg.experimental !== undefined) pipelineCfg.experimental = Boolean(msg.experimental);
      if (msg.logInvRate !== undefined) pipelineCfg.logInvRate = Math.max(1, Math.min(3, Math.floor(Number(msg.logInvRate) || 1)));
      if (msg.asyncVerify !== undefined) pipelineCfg.asyncVerify = Boolean(msg.asyncVerify);
      pipelineActive = true;
      schedulePipelineStep();
      return;
    }

    if (msg.type === "pipeline_update") {
      if (msg.inputMask !== undefined) pipelineCfg.inputMask = msg.inputMask >>> 0;
      if (msg.numTics !== undefined) pipelineCfg.numTics = Math.max(1, Math.min(128, Math.floor(Number(msg.numTics) || 1)));
      if (msg.experimental !== undefined) pipelineCfg.experimental = Boolean(msg.experimental);
      if (msg.logInvRate !== undefined) pipelineCfg.logInvRate = Math.max(1, Math.min(3, Math.floor(Number(msg.logInvRate) || 1)));
      if (msg.asyncVerify !== undefined) pipelineCfg.asyncVerify = Boolean(msg.asyncVerify);
      schedulePipelineStep();
      return;
    }

    if (msg.type === "pipeline_stop") {
      pipelineActive = false;
      clearPipelineBackoff();
      return;
    }

    if (msg.type === "prove") {
      await executeProveBatch(msg, false);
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
