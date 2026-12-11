// Runs a wasm32-wasip1 test binary under Node's WASI, for wasm_test.py.
//   node run_wasi.mjs <test.wasm> [test harness arguments...]
// Host functions the binary imports beyond WASI (Extism's) throw if called: tests call the
// plugin's traits directly, so they never should.
import { readFile } from 'node:fs/promises';
import { WASI } from 'node:wasi';

const [file, ...args] = process.argv.slice(2);
const wasi = new WASI({ version: 'preview1', args: ['test', ...args], env: {}, returnOnExit: true });
const module = await WebAssembly.compile(await readFile(file));
const imports = wasi.getImportObject();
for (const { module: from, name } of WebAssembly.Module.imports(module)) {
  imports[from] ??= {};
  imports[from][name] ??= () => {
    throw new Error(`the test called the host function ${from}.${name}`);
  };
}
const instance = await WebAssembly.instantiate(module, imports);
process.exitCode = wasi.start(instance);
