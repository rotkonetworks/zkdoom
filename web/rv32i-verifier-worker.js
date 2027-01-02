// Dedicated ES-module Verifier Worker for zkDOOM RV32IM (BitZ-native ligerito-vm).
// Overlaps CPU proof verification with GPU proof generation so the resident
// WebGPU prover can start the next batch immediately after emitting proof_payload.

let verifier = null;
let actualThreads = 1;
let initialized = false;
let available = false;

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
      const mod = await import(msg.wasmJsUrl);
      if (msg.wasmModule) {
        await mod.default({ module_or_path: msg.wasmModule });
      } else {
        await mod.default();
      }

      const hw = Math.max(1, (self.navigator && self.navigator.hardwareConcurrency) || 4);
      const want = Math.max(1, Math.floor(Number(msg.threads) || Math.min(4, hw)));
      if (msg.isolated && want > 1 && typeof mod.initThreadPool === "function") {
        try {
          await withTimeout(mod.initThreadPool(want), 12000, `initThreadPool(${want})`);
          actualThreads = want;
        } catch (poolErr) {
          actualThreads = 1;
          self.postMessage({
            type: "warn",
            warning: `verifier initThreadPool(${want}) failed, falling back to 1 CPU: ${String(poolErr)}`,
          });
        }
      } else {
        actualThreads = 1;
      }

      if (typeof mod.LigeritoVmLogicVerifier !== "function") {
        initialized = true;
        available = false;
        verifier = null;
        self.postMessage({
          type: "ready",
          available: false,
          threads: actualThreads,
        });
        return;
      }

      verifier = new mod.LigeritoVmLogicVerifier(new Uint8Array(msg.logicElfBytes));
      initialized = true;
      available = true;
      self.postMessage({
        type: "ready",
        available: true,
        threads: actualThreads,
      });
      return;
    }

    if (msg.type === "faulty_audit") {
      if (!initialized || !available || !verifier) {
        throw new Error("verifier worker unavailable");
      }
      if (typeof verifier.run_faulty_frame_audit !== "function") {
        throw new Error("run_faulty_frame_audit unavailable in this WASM build");
      }
      const bytes = msg.payload instanceof Uint8Array
        ? msg.payload
        : new Uint8Array(msg.payload);
      const jsonStr = verifier.run_faulty_frame_audit(bytes);
      const report = JSON.parse(jsonStr);
      self.postMessage({
        type: "faulty_audit_result",
        reqId: msg.reqId,
        report,
      });
      return;
    }

    if (msg.type === "verify") {
      if (!initialized || !available || !verifier) {
        throw new Error("verifier worker unavailable");
      }
      const bytes = msg.payload instanceof Uint8Array
        ? msg.payload
        : new Uint8Array(msg.payload);
      const t0 = performance.now();
      const res = typeof verifier.verify_payload === "function"
        ? verifier.verify_payload(bytes)
        : typeof verifier.verify_proof === "function"
          ? verifier.verify_proof(bytes)
          : verifier.verify(bytes);
      const totalWallMs = performance.now() - t0;
      const isObj = res !== null && typeof res === "object";
      const ok = isObj ? Boolean(res.ok) : Boolean(res);
      const verifyMs = isObj && Number.isFinite(res.verify_ms) ? res.verify_ms : totalWallMs;
      const stateHash = isObj && res.state_hash != null ? (res.state_hash >>> 0) : 0;
      self.postMessage({
        type: "verified",
        reqId: msg.reqId,
        ok,
        verify_ms: verifyMs,
        state_hash: stateHash,
        total_wall_ms: totalWallMs,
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
