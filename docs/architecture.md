# Rust project architecture

The [technical stack](stack.md) has been selected; the components remain to be implemented. The specific user journey and model will be chosen according to the [project objectives](objectives.md).

## User journey

A shelter prepares a campaign. An animal enthusiast takes part in a digital interaction; the system provides a useful recommendation or personalized experience. The journey offers a way to contribute and makes the destination of funds clear. The campaign manager tracks contributions and funds intended for the shelter.

The interface, inference, and payment flow must form a verifiable journey. The model is not responsible for confirming that a payment has been received.

```mermaid
flowchart TD
    User[User] --> Web[Leptos / WASM]
    Web --> Bridge[JavaScript adapter]
    Bridge --> ORT[ONNX Runtime Web]
    ORT --> Local[WebGPU or local WASM CPU]
    Web --> API[Actix Web]
    API --> SQL[SQLx / PostgreSQL]
    API --> Payments[Stripe if eligible or simulation]
    API --> Obs[Tracing / Prometheus]
    Data[Polars / data] --> Train[Burn or Python research]
    Train --> Validation[Kaggle / Python validation]
    Validation --> ONNX[Versioned ONNX artifact]
    ONNX --> ORT
    ONNX --> Burn[Burn import via burn-onnx]
```

## Frontend and local inference

Leptos drives the interface. A JavaScript adapter dedicated to inference will connect Rust/WASM to ONNX Runtime Web through `wasm-bindgen`, following the [Leptos JavaScript integration guide](https://book.leptos.dev/web_sys.html).

The browser runtime uses JavaScript APIs. WebGPU and WASM CPU modes are documented in [ONNX Runtime Web](https://onnxruntime.ai/docs/get-started/with-javascript/web.html) and its [WebGPU guide](https://onnxruntime.ai/docs/tutorials/web/ep-webgpu.html). We will test the model and its operators, then test a local WASM fallback when WebGPU is unavailable. The interface will show an explicit state when inference is unavailable.

Burn handles Rust models; ONNX Runtime Web executes the ONNX artifact in the browser. Running the same model in both engines continuously is not planned.

## Model pipeline

1. Prepare and analyze data with Polars and the necessary research tools.
2. Establish a baseline, then train or adapt the model with Burn or Python.
3. Validate quality and analyze errors in the Kaggle/Python notebook.
4. Produce an ONNX artifact with documented preprocessing, dimensions, types, version, and checksum.
5. Compare reference, ONNX, and browser outputs on the same examples.
6. Measure quality, latency, memory, and distribution costs before integration.

The [Burn documentation](https://burn.dev/books/burn/onnx-import.html) describes imports through `burn-onnx` and an ONNX export feature that is still experimental. The prototype will verify compatible operators, dimensions, and versions before adopting the Burn → ONNX path. A model researched in Python may be exported and then imported into Burn if compatible. Exporting a model does not establish numerical parity.

## Backend and data

Actix Web handles business rules; SQLx handles PostgreSQL access and migrations. The browser displays contributions; the backend controls their status and, for real payments, confirmation from the provider. Simulated payments remain identifiable in both data and screens.

Tracing and Prometheus will track server operations and resources. Browser measurements will use a dedicated protocol; Criterion will cover native Rust components.

## Deployment and limitations

Docker and GitHub Actions will build, verify, and deliver the components. The first version will favor a simple backend and local inference, treating the [cost targets](stack.md) as criteria to measure.

A popularity or adoption result does not directly measure donations. Financial gains will remain hypotheses until supported by the [impact measurements](objectives.md).
