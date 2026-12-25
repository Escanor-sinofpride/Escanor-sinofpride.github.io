// Lazy-loads Three.js + scene3d.js only when entering the 3D workspace.
(function () {
  if (window.__rhinoViewport) return;
  let loading = false;
  let pending = {
    init: null,
    state: null,
    gh: null,
    theme: null,
    paused: null,
    isolate: null,
  };

  function loadScript(src, onload) {
    const s = document.createElement("script");
    s.src = src;
    s.async = true;
    s.onload = onload;
    document.body.appendChild(s);
  }

  function ensureLoaded() {
    if (loading) return;
    loading = true;
    loadScript("assets/three.min.js", () => {
      loadScript("assets/scene3d.js", () => {
        const real = window.__rhinoViewport;
        if (!real) return;
        if (pending.init) {
          real.init(pending.init[0], pending.init[1], pending.init[2]);
        }
        if (pending.theme !== null) real.setTheme(pending.theme);
        if (pending.gh) real.updateGhSandbox(pending.gh);
        if (pending.state) {
          real.updateState(
            pending.state[0],
            pending.state[1],
            pending.state[2],
            pending.state[3]
          );
        }
        if (pending.isolate) {
          real.isolateModel(
            pending.isolate[0],
            pending.isolate[1],
            pending.isolate[2],
            pending.isolate[3]
          );
        }
        if (pending.paused !== null) real.setPaused(pending.paused);
      });
    });
  }

  window.__rhinoViewport = {
    init(canvasId, isLight, reducedMotion) {
      pending.init = [canvasId, isLight, reducedMotion];
      ensureLoaded();
    },
    updateState(kindsJson, count, twist, height) {
      pending.state = [kindsJson, count, twist, height];
    },
    orbitDelta() {},
    zoomDelta() {},
    pointerDown3d() { return false; },
    pointerMove3d() { return false; },
    pointerUp3d() { return false; },
    setTheme(isLight) {
      pending.theme = isLight;
    },
    setPaused(paused) {
      pending.paused = paused;
    },
    updateGhSandbox(payloadJson) {
      pending.gh = payloadJson;
    },
    setModelConfig() {},
    focusModel() {},
    isolateModel(key, count, twist, height) {
      pending.isolate = [key, count, twist, height];
    },
  };
})();
