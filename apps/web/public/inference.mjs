// Runtime injection keeps the model and ONNX Runtime bundle out of the starter.
// Supply the imported onnxruntime-web module and a verified ONNX artifact later.
export async function createLocalSession({
  runtime,
  bytes,
  sha256,
  preferWebGpu = Boolean(globalThis.navigator?.gpu),
}) {
  if (!(bytes instanceof Uint8Array) || bytes.byteLength === 0) {
    throw new TypeError("Model bytes must be a nonempty Uint8Array.");
  }
  if (!/^[a-f0-9]{64}$/i.test(sha256 ?? "")) {
    throw new TypeError("Expected SHA-256 must contain 64 hexadecimal characters.");
  }
  const digest = await globalThis.crypto.subtle.digest("SHA-256", bytes);
  const actual = Array.from(new Uint8Array(digest), b => b.toString(16).padStart(2, "0")).join("");
  if (actual !== sha256.toLowerCase()) {
    throw new Error("Model checksum mismatch.");
  }
  if (!runtime?.InferenceSession?.create) {
    throw new TypeError("Supply an ONNX Runtime Web module.");
  }
  if (preferWebGpu) {
    try {
      return await runtime.InferenceSession.create(bytes, { executionProviders: ["webgpu", "wasm"] });
    } catch {
      // Recreate on local CPU when the GPU session cannot be initialized.
    }
  }
  return runtime.InferenceSession.create(bytes, { executionProviders: ["wasm"] });
}
