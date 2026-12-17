import test from "node:test";
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { createLocalSession } from "../apps/web/public/inference.mjs";

const bytes = new Uint8Array([1, 2, 3]);
const sha256 = createHash("sha256").update(bytes).digest("hex");

test("rejects changed artifacts before initializing a runtime", async () => {
  let calls = 0;
  const runtime = { InferenceSession: { create: async () => { calls++; } } };
  await assert.rejects(createLocalSession({ runtime, bytes, sha256: "0".repeat(64) }), /checksum mismatch/);
  assert.equal(calls, 0);
});

test("retries a failed GPU session on local WASM", async () => {
  const providers = [];
  const expected = { release() {} };
  const runtime = { InferenceSession: { create: async (_, options) => {
    providers.push(options.executionProviders);
    if (providers.length === 1) throw new Error("GPU unavailable");
    return expected;
  } } };
  assert.equal(await createLocalSession({ runtime, bytes, sha256, preferWebGpu: true }), expected);
  assert.deepEqual(providers, [["webgpu", "wasm"], ["wasm"]]);
});

test("preserves CPU failures instead of reporting successful inference", async () => {
  const runtime = { InferenceSession: { create: async () => { throw new Error("unsupported model"); } } };
  await assert.rejects(createLocalSession({ runtime, bytes, sha256, preferWebGpu: false }), /unsupported model/);
});

test("does not require WebGPU for local execution", async () => {
  const runtime = { InferenceSession: { create: async (_, options) => options.executionProviders } };
  assert.deepEqual(await createLocalSession({ runtime, bytes, sha256, preferWebGpu: false }), ["wasm"]);
});
