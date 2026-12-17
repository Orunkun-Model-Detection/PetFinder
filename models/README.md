# Model artifacts

No trained model is included.

The Rust inference crate validates relative ONNX artifact paths, SHA-256 metadata and nonzero tensor dimensions. The browser adapter accepts bytes and an expected SHA-256, validates the checksum and requests WebGPU with a local WASM fallback.

The adapter does not bundle ONNX Runtime Web or a model. Supply a pinned runtime and a compatible, evaluated model after selecting the problem and data. Node tests use a fake runtime to test loading and failure handling; they do not establish model quality or numerical parity.

Store large weights outside Git. Version their manifest, preprocessing, input/output contract, checksum, data provenance and evaluation report. Keep downloaded weights in the ignored `models/artifacts/` directory.
