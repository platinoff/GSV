// JS glue for newyear.wasm (no wasm-bindgen). Renders RGBA buffer to canvas.
(async () => {
  const canvas = document.getElementById('scene');
  const fpsEl = document.getElementById('fps');
  const msEl = document.getElementById('ms');
  const stepEl = document.getElementById('stepms');
  const statusEl = document.getElementById('status');
  const framesEl = document.getElementById('frames');

  const resp = await fetch('./newyear.wasm');
  const bytes = await resp.arrayBuffer();
  const { instance } = await WebAssembly.instantiate(bytes, {});
  const ex = instance.exports;
  const w = ex.width();
  const h = ex.height();
  canvas.width = w;
  canvas.height = h;
  const ctx = canvas.getContext('2d');
  const img = ctx.createImageData(w, h);

  ex.init((Date.now() & 0xffffffff) >>> 0);
  statusEl.textContent = `wasm loaded: ${w}x${h}, exports=${Object.keys(ex).join(',')}`;

  let last = performance.now();
  let acc = 0;
  let n = 0;
  let minFrame = 1e9;
  let maxFrame = 0;

  function tick(now) {
    const dt = now - last;
    last = now;
    minFrame = Math.min(minFrame, dt);
    maxFrame = Math.max(maxFrame, dt);

    const t0 = performance.now();
    ex.step();
    const stepMs = performance.now() - t0;

    const ptr = ex.buf_ptr();
    const mem = new Uint8ClampedArray(ex.memory.buffer, ptr, w * h * 4);
    // WASM buffer is RGBA u32 (little-endian) already compatible with ImageData.
    img.data.set(mem);
    ctx.putImageData(img, 0, 0);

    acc += dt;
    n++;
    if (acc >= 500) {
      const fps = (n * 1000) / acc;
      fpsEl.textContent = fps.toFixed(1);
      msEl.textContent = (acc / n).toFixed(2);
      stepEl.textContent = stepMs.toFixed(3);
      framesEl.textContent = String(ex.frame());
      document.getElementById('minmax').textContent = `${minFrame.toFixed(2)} / ${maxFrame.toFixed(2)}`;
      acc = 0; n = 0; minFrame = 1e9; maxFrame = 0;
    } else {
      stepEl.textContent = stepMs.toFixed(3);
      framesEl.textContent = String(ex.frame());
    }
    requestAnimationFrame(tick);
  }
  requestAnimationFrame(tick);
})().catch((e) => {
  document.getElementById('status').textContent = 'error: ' + e;
  console.error(e);
});
