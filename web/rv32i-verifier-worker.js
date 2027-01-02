// Dedicated ES-module Verifier Worker for zkDOOM RV32IM (BitZ-native ligerito-vm).
// Overlaps CPU proof verification with GPU proof generation so the resident
// WebGPU prover can start the next batch immediately after emitting proof_payload.
// Receives proof payloads zero-copy directly from rv32i-prover-worker.js over a
// MessagePort and retains the last verified payload in-worker for faulty-frame audits.

let verifier = null;
let actualThreads = 1;
let initialized = false;
let available = false;
let proverPort = null;
let proverPortGen = 0;
let lastVerifiedPayload = null;
let lastVerifiedHash = null;
let prevVerifiedPayload = null;
let prevVerifiedHash = null;
let logicElfBytes = null;
let altElfBytes = null;

function auditPayloadCount() {
  if (lastVerifiedPayload && prevVerifiedPayload) return 2;
  if (lastVerifiedPayload) return 1;
  return 0;
}

function runSuite(suite, msg) {
  const t0 = performance.now();
  if (msg.altElfBytes) {
    altElfBytes = msg.altElfBytes instanceof Uint8Array
      ? msg.altElfBytes
      : new Uint8Array(msg.altElfBytes);
  }
  const primary = msg.payload
    ? (msg.payload instanceof Uint8Array ? msg.payload : new Uint8Array(msg.payload))
    : lastVerifiedPayload;
  if (suite === "tamper") {
    if (!primary) throw new Error("no verified proof payload yet");
    const r = JSON.parse(verifier.run_faulty_frame_audit(primary));
    return { suite: "tamper", ...r };
  }
  if (suite === "bitflip") {
    if (!primary) throw new Error("no verified proof payload yet");
    return JSON.parse(verifier.run_bitflip_audit(primary));
  }
  if (suite === "replay") {
    if (!lastVerifiedPayload || !prevVerifiedPayload) {
      return {
        suite: "replay",
        honest_ok: false,
        rejected: 0,
        total: 2,
        skipped: true,
        reason: "skipped_need_2_proofs",
        elapsed_ms: performance.now() - t0,
        cases: [],
      };
    }
    return JSON.parse(verifier.run_replay_audit(prevVerifiedPayload, lastVerifiedPayload));
  }
  if (suite === "wrong_guest") {
    if (!primary) throw new Error("no verified proof payload yet");
    if (!altElfBytes) throw new Error("alternate guest ELF not provided");
    return JSON.parse(verifier.run_wrong_guest_audit(primary, altElfBytes));
  }
  if (suite === "forged_prove") {
    if (!logicElfBytes) throw new Error("logic ELF bytes unavailable in verifier worker");
    return JSON.parse(verifier.run_forged_prove_audit(logicElfBytes));
  }
  if (suite === "inspect") {
    if (!primary) throw new Error("no verified proof payload yet");
    return JSON.parse(verifier.inspect_payload(primary));
  }
  throw new Error(`unknown validity suite: ${suite}`);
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

function detachProverPort() {
  if (proverPort) {
    try {
      proverPort.onmessage = null;
      proverPort.close();
    } catch (_) {}
    proverPort = null;
  }
  proverPortGen = 0;
}

function handleVerifyMessage(msg, fromProver) {
  const reqId = msg.reqId;
  const gen = msg.gen;
  try {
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
    const hashMismatch =
      msg.expectedStateHash != null &&
      stateHash !== 0 &&
      (stateHash >>> 0) !== (msg.expectedStateHash >>> 0);
    if (ok && !hashMismatch && bytes.byteLength > 0) {
      // Retain up to 2 distinct verified payloads zero-copy for live soundness audits.
      if (lastVerifiedPayload && lastVerifiedHash !== stateHash) {
        prevVerifiedPayload = lastVerifiedPayload;
        prevVerifiedHash = lastVerifiedHash;
      }
      lastVerifiedPayload = bytes;
      lastVerifiedHash = stateHash;
    }
    if (fromProver && proverPort && (gen == null || gen === proverPortGen)) {
      proverPort.postMessage({ type: "verify_ack", reqId });
    }
    self.postMessage({
      type: "verified",
      reqId,
      direct: fromProver,
      gen,
      ok,
      verify_ms: verifyMs,
      state_hash: stateHash,
      total_wall_ms: totalWallMs,
      hasAuditPayload: Boolean(lastVerifiedPayload),
      auditPayloadCount: auditPayloadCount(),
    });
  } catch (err) {
    if (fromProver && proverPort && (gen == null || gen === proverPortGen)) {
      try { proverPort.postMessage({ type: "verify_ack", reqId }); } catch (_) {}
    }
    self.postMessage({
      type: "error",
      reqId,
      direct: fromProver,
      gen,
      error: String(err),
    });
  }
}

function attachProverPort(port, gen) {
  detachProverPort();
  if (!port) return;
  proverPort = port;
  proverPortGen = Number(gen) || 0;
  proverPort.onmessage = (ev) => {
    const m = ev.data || {};
    if (m.type === "verify") {
      handleVerifyMessage(m, true);
    }
  };
  if (typeof proverPort.start === "function") {
    proverPort.start();
  }
}

self.onmessage = async (e) => {
  const msg = e.data || {};
  try {
    if (msg.type === "init") {
      lastVerifiedPayload = null;
      lastVerifiedHash = null;
      prevVerifiedPayload = null;
      prevVerifiedHash = null;
      altElfBytes = null;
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

      const elfView = msg.logicElfBytes instanceof Uint8Array
        ? msg.logicElfBytes
        : new Uint8Array(msg.logicElfBytes);
      logicElfBytes = elfView.slice();
      verifier = new mod.LigeritoVmLogicVerifier(elfView);
      initialized = true;
      available = true;
      self.postMessage({
        type: "ready",
        available: true,
        threads: actualThreads,
      });
      return;
    }

    if (msg.type === "attach_prover_port") {
      attachProverPort(msg.port, msg.gen);
      return;
    }

    if (msg.type === "detach_prover_port") {
      detachProverPort();
      return;
    }

    if (msg.type === "faulty_audit") {
      if (!initialized || !available || !verifier) {
        throw new Error("verifier worker unavailable");
      }
      if (typeof verifier.run_faulty_frame_audit !== "function") {
        throw new Error("run_faulty_frame_audit unavailable in this WASM build");
      }
      const bytes = msg.payload
        ? (msg.payload instanceof Uint8Array ? msg.payload : new Uint8Array(msg.payload))
        : lastVerifiedPayload;
      if (!bytes || bytes.byteLength === 0) {
        throw new Error("no verified proof payload available yet (enable Async verify & let 1 proof finish)");
      }
      const jsonStr = verifier.run_faulty_frame_audit(bytes);
      const report = JSON.parse(jsonStr);
      self.postMessage({
        type: "faulty_audit_result",
        reqId: msg.reqId,
        report,
      });
      return;
    }

    if (msg.type === "validity_suite") {
      if (!initialized || !available || !verifier) {
        throw new Error("verifier worker unavailable");
      }
      const suite = String(msg.suite || "full");
      if (suite === "full") {
        const t0 = performance.now();
        const tamper = runSuite("tamper", msg);
        const bitflip = runSuite("bitflip", msg);
        const replay = runSuite("replay", msg);
        const wrong_guest = runSuite("wrong_guest", msg);
        const forged_prove = runSuite("forged_prove", msg);
        const inspect = runSuite("inspect", msg);
        const suites = { tamper, bitflip, replay, wrong_guest, forged_prove };
        let total = 0;
        let rejected = 0;
        let all_ok = true;
        for (const s of Object.values(suites)) {
          total += Number(s.total || 0);
          rejected += Number(s.rejected || 0);
          if (s.skipped || !s.honest_ok || s.rejected !== s.total) {
            all_ok = false;
          }
        }
        self.postMessage({
          type: "validity_suite_result",
          reqId: msg.reqId,
          suite: "full",
          report: {
            suite: "full",
            total,
            rejected,
            all_ok,
            elapsed_ms: performance.now() - t0,
            suites,
            inspect,
          },
        });
        return;
      }
      const report = runSuite(suite, msg);
      self.postMessage({
        type: "validity_suite_result",
        reqId: msg.reqId,
        suite,
        report,
      });
      return;
    }

    if (msg.type === "verify") {
      handleVerifyMessage(msg, false);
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
