const ready = WebAssembly.instantiateStreaming(fetch("press_two.wasm")).then(r => r.instance.exports);

onmessage = async ({ data }) => {
  const x = await ready;
  const n = x.plans(data.en, data.es, data.ahtEn, data.ahtEs, data.patience, data.target / 100, 6);
  const rows = [];
  if (n > 0) {
    const f = new Float64Array(x.memory.buffer, x.out_ptr(), n * 5);
    for (let i = 0; i < n; i++) {
      const [english, spanish, bilingual, lostEn, lostEs] = f.slice(i * 5, i * 5 + 5);
      rows.push({ english, spanish, bilingual, lostEn, lostEs, total: english + spanish + bilingual });
    }
  }
  postMessage({ rows });
};
