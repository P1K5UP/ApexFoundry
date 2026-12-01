import { readFile } from "node:fs/promises";
import { performance } from "node:perf_hooks";

const wasmPath = new URL("../target/wasm32-unknown-unknown/release/apexfoundry_core_prototype.wasm", import.meta.url);
const bytes = await readFile(wasmPath);
const { instance } = await WebAssembly.instantiate(bytes);
const api = instance.exports;

if (typeof api.apexfoundry_core_contract_version !== "function" ||
    typeof api.apexfoundry_core_run_benchmark !== "function") {
  throw new Error("Required ApexFoundry WASM exports are missing.");
}

const contractVersion = api.apexfoundry_core_contract_version();
if (contractVersion !== 1) {
  throw new Error(`Unexpected core contract version: ${contractVersion}`);
}

console.log("ApexFoundry native/WASM parity workload — WebAssembly in Node.js");
console.log(`Node ${process.version}; contract version ${contractVersion}`);
console.log("Release WASM; workload and allocations execute inside the shared Rust benchmark function.");

for (const count of [1_000, 10_000, 100_000]) {
  const iterations = Math.max(Math.floor(2_000_000 / count), 20);

  // Warm-up the same exported function before collecting timings.
  for (let i = 0; i < 3; i++) {
    api.apexfoundry_core_run_benchmark(count, iterations);
  }

  for (let run = 1; run <= 5; run++) {
    const start = performance.now();
    const checksum = api.apexfoundry_core_run_benchmark(count, iterations);
    const elapsedMs = performance.now() - start;
    if (!Number.isFinite(checksum)) {
      throw new Error(`Benchmark returned a non-finite checksum for n=${count}`);
    }
    console.log(
      `n=${String(count).padStart(7)} iterations=${String(iterations).padStart(7)} run=${run} elapsedMs=${elapsedMs.toFixed(3)} checksum=${checksum.toFixed(6)}`
    );
  }
}
