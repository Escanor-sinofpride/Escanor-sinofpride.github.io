(function () {
  const MORPH_MS = 800;
  const SKILL_RATINGS = [8, 8, 8, 8, 7, 7, 6, 6, 5];

  const state = {
    initialized: false,
    renderer: null,
    scene: null,
    camera: null,
    grid: null,
    driftPoints: null,
    rootGroup: null,
    groups: new Map(),
    activeKinds: [],
    params: { count: 8, twist: 0.35, height: 1.0 },
    modelConfigs: {},
    isLight: false,
    reducedMotion: false,
    orbit: { theta: 0.68, phi: 0.92, radius: 13.5, targetX: 0, targetY: 1.0, targetZ: 0 },
    camTween: null,
    morphStart: 0,
    handles: [],
    activeHandle: null,
    dragPlane: null,
    raycaster: null,
    attrCircles: [],
    attrBoxes: [],
    attrPos: null,
    attrStrength: 2.0,
    attrDirty: false,
  };

  function easeOutCubic(t) {
    return 1 - Math.pow(1 - t, 3);
  }

  function themePalette(isLight) {
    return isLight
      ? {
          bg: 0xf4f3ef,
          gridMain: 0x94a3b8,
          gridSub: 0xcbd5e1,
          drift: 0x64748b,
          ambient: 0xffffff,
          dir: 0xfffbeb,
        }
      : {
          bg: 0x090a0c,
          gridMain: 0x334155,
          gridSub: 0x1e293b,
          drift: 0x475569,
          ambient: 0xdbeafe,
          dir: 0xffffff,
        };
  }

  function clearGroup(grp) {
    while (grp.children.length > 0) {
      const child = grp.children[0];
      grp.remove(child);
      if (child.children && child.children.length > 0) {
        clearGroup(child);
      }
      if (child.geometry) child.geometry.dispose();
      if (child.material) {
        if (Array.isArray(child.material)) child.material.forEach((m) => m.dispose());
        else child.material.dispose();
      }
    }
  }

  function buildGeometryForKind(kind, params, isLight) {
    const grp = new THREE.Group();
    const count = Math.max(3, Math.round(params.count));
    const twist = params.twist;
    const height = params.height;

    const accentMap = {
      projects: isLight ? 0xd97706 : 0xfb923c,
      experience: isLight ? 0xdb2777 : 0xf472b6,
      skills: isLight ? 0x059669 : 0x34d399,
      education: isLight ? 0x7c3aed : 0xa78bfa,
      certs: isLight ? 0xca8a04 : 0xfacc15,
      copyrights: isLight ? 0xe11d48 : 0xfb7185,
      book: isLight ? 0x4f46e5 : 0x818cf8,
      competitions: isLight ? 0x2563eb : 0x60a5fa,
    };
    const color = accentMap[kind] || 0x38bdf8;
    const solidMat = new THREE.MeshStandardMaterial({
      color,
      roughness: 0.38,
      metalness: 0.15,
      transparent: true,
      opacity: 0.72,
    });
    const wireMat = new THREE.LineBasicMaterial({
      color,
      transparent: true,
      opacity: 0.92,
    });

    if (kind === "projects") {
      // Parametric waffle structure
      const ribCount = Math.min(14, count);
      const span = 3.6;
      for (let i = 0; i < ribCount; i++) {
        const t = i / (ribCount - 1) - 0.5;
        const h = (1.1 + 0.7 * Math.cos(t * Math.PI)) * height;
        const geoX = new THREE.BoxGeometry(span, h, 0.06);
        const meshX = new THREE.Mesh(geoX, solidMat);
        meshX.position.set(0, h * 0.5, t * span);
        meshX.rotation.y = twist * t * 0.6;
        grp.add(meshX);

        const geoZ = new THREE.BoxGeometry(0.06, h * 0.92, span);
        const meshZ = new THREE.Mesh(geoZ, solidMat);
        meshZ.position.set(t * span, h * 0.46, 0);
        meshZ.rotation.y = twist * t * 0.6;
        grp.add(meshZ);
      }
    } else if (kind === "experience") {
      // Terrain point cloud
      const seg = Math.min(26, count * 2 + 8);
      const pts = [];
      for (let ix = 0; ix <= seg; ix++) {
        for (let iz = 0; iz <= seg; iz++) {
          const x = (ix / seg - 0.5) * 4.2;
          const z = (iz / seg - 0.5) * 4.2;
          const y =
            (0.25 +
              1.4 * Math.exp(-(x * x + z * z) * 0.45) +
              0.25 * Math.sin(x * 2.2 + twist * 2.0) * Math.cos(z * 2.2)) *
            height;
          pts.push(x, y, z);
        }
      }
      const pGeo = new THREE.BufferGeometry();
      pGeo.setAttribute("position", new THREE.Float32BufferAttribute(pts, 3));
      const pMat = new THREE.PointsMaterial({ color, size: 0.09 });
      grp.add(new THREE.Points(pGeo, pMat));
    } else if (kind === "skills") {
      // 3D towers, height = rating
      const n = SKILL_RATINGS.length;
      const radius = 1.65;
      for (let i = 0; i < n; i++) {
        const ang = (i / n) * Math.PI * 2 + twist;
        const h = (SKILL_RATINGS[i] / 10) * 2.9 * height;
        const geo = new THREE.BoxGeometry(0.42, h, 0.42);
        const mesh = new THREE.Mesh(geo, solidMat);
        mesh.position.set(Math.cos(ang) * radius, h * 0.5, Math.sin(ang) * radius);
        mesh.rotation.y = -ang;
        grp.add(mesh);
      }
    } else if (kind === "education") {
      // Stacked floor plates
      const floors = Math.min(12, count);
      for (let f = 0; f < floors; f++) {
        const w = 2.6 - f * 0.1;
        const geo = new THREE.BoxGeometry(w, 0.14, w * 0.72);
        const mesh = new THREE.Mesh(geo, solidMat);
        mesh.position.set(0, 0.25 + f * 0.34 * height, 0);
        mesh.rotation.y = f * twist * 0.22;
        grp.add(mesh);
      }
    } else if (kind === "certs" || kind === "copyrights" || kind === "book") {
      // Floating image planes
      const planes = kind === "certs" ? 4 : kind === "copyrights" ? 3 : 4;
      for (let i = 0; i < planes; i++) {
        const t = i - (planes - 1) / 2;
        const geo = new THREE.PlaneGeometry(1.15, 1.5);
        const mesh = new THREE.Mesh(geo, solidMat);
        mesh.position.set(t * 0.95, (1.35 + (i % 2) * 0.35) * height, t * 0.32);
        mesh.rotation.y = twist * 0.45 + t * 0.18;
        const edges = new THREE.EdgesGeometry(geo);
        const line = new THREE.LineSegments(edges, wireMat);
        mesh.add(line);
        grp.add(mesh);
      }
    } else if (kind === "competitions") {
      // Ring of small massing blocks
      const blocks = Math.min(18, Math.max(6, count + 4));
      const rad = 1.95;
      for (let i = 0; i < blocks; i++) {
        const ang = (i / blocks) * Math.PI * 2;
        const bh = (0.45 + ((i * 7) % 5) * 0.22) * height;
        const geo = new THREE.BoxGeometry(0.36, bh, 0.36);
        const mesh = new THREE.Mesh(geo, solidMat);
        mesh.position.set(Math.cos(ang) * rad, bh * 0.5, Math.sin(ang) * rad);
        mesh.rotation.y = ang + twist;
        grp.add(mesh);
      }
    }

    return grp;
  }

  function rebuildActiveGeometries() {
    if (!state.initialized) return;
    if (state.ghGroup) {
      clearGroup(state.ghGroup);
    }

    const activeSet = new Set(state.activeKinds);
    for (const [kind, entry] of state.groups.entries()) {
      if (!activeSet.has(kind)) {
        clearGroup(entry.group);
        state.rootGroup.remove(entry.group);
        state.groups.delete(kind);
      }
    }

    const total = state.activeKinds.length;
    const spacing = 5.4;
    state.activeKinds.forEach((kind, idx) => {
      const targetX = (idx - (total - 1) / 2) * spacing;
      const perCfg = state.modelConfigs[kind];
      const effParams = perCfg
        ? { count: perCfg.count, twist: perCfg.twist, height: perCfg.height }
        : state.params;
      const fresh = buildGeometryForKind(kind, effParams, state.isLight);
      fresh.visible = perCfg ? perCfg.visible : true;

      if (state.groups.has(kind)) {
        const existing = state.groups.get(kind);
        existing.group.visible = fresh.visible;
        const prevX = existing.group.position.x;
        clearGroup(existing.group);
        while (fresh.children.length > 0) {
          existing.group.add(fresh.children[0]);
        }
        existing.startX = prevX;
        existing.targetX = targetX;
        existing.startScale = existing.group.scale.x;
        existing.targetScale = 1.0;
      } else {
        fresh.position.set(targetX, 0, 0);
        fresh.scale.set(0.01, 0.01, 0.01);
        state.rootGroup.add(fresh);
        state.groups.set(kind, {
          group: fresh,
          startX: targetX,
          targetX,
          startScale: 0.01,
          targetScale: 1.0,
        });
      }
    });

    state.morphStart = performance.now();
    if (state.driftPoints) {
      state.driftPoints.visible = total === 0;
    }
  }

  function updateCamera() {
    if (!state.camera) return;
    const { theta, phi, radius, targetX, targetY, targetZ } = state.orbit;
    const x = targetX + radius * Math.sin(phi) * Math.sin(theta);
    const y = targetY + radius * Math.cos(phi);
    const z = targetZ + radius * Math.sin(phi) * Math.cos(theta);
    state.camera.position.set(x, y, z);
    state.camera.lookAt(targetX, targetY, targetZ);
  }

  function animate(now) {
    if (state.paused) return;
    state.rafId = requestAnimationFrame(animate);
    if (!state.initialized) return;

    if (state.camTween) {
      const ct = state.camTween;
      const p = state.reducedMotion ? 1 : Math.min(1, (now - ct.start) / ct.dur);
      const ce = easeOutCubic(p);
      state.orbit.theta = ct.fromTheta + (ct.toTheta - ct.fromTheta) * ce;
      state.orbit.phi = ct.fromPhi + (ct.toPhi - ct.fromPhi) * ce;
      state.orbit.radius = ct.fromRadius + (ct.toRadius - ct.fromRadius) * ce;
      state.orbit.targetX = ct.fromTX + (ct.toTX - ct.fromTX) * ce;
      state.orbit.targetY = ct.fromTY + (ct.toTY - ct.fromTY) * ce;
      state.orbit.targetZ = ct.fromTZ + (ct.toTZ - ct.fromTZ) * ce;
      updateCamera();
      if (p >= 1) state.camTween = null;
    }

    const elapsedMorph = state.reducedMotion ? MORPH_MS : now - state.morphStart;
    const t = Math.min(1, Math.max(0, elapsedMorph / MORPH_MS));
    const e = easeOutCubic(t);

    for (const entry of state.groups.values()) {
      entry.group.position.x = entry.startX + (entry.targetX - entry.startX) * e;
      const sc = entry.startScale + (entry.targetScale - entry.startScale) * e;
      entry.group.scale.set(sc, sc, sc);
      if (!state.reducedMotion && state.activeKinds.length > 0) {
        entry.group.rotation.y = Math.sin(now * 0.00035) * 0.08;
      }
    }

    if (state.driftPoints && state.driftPoints.visible && !state.reducedMotion) {
      state.driftPoints.rotation.y = now * 0.00008;
    }

    if (state.bouncySim && state.ghGroup && state.ghGroup.children.length > 0) {
      const sim = state.bouncySim;
      const N = sim.n;
      const pos = sim.pos;
      const vel = sim.vel;
      const rest = sim.rest;
      const k = sim.stiff * 0.25;
      const g = -sim.grav * 0.04;
      const dmp = sim.damp;
      const idx = (r, c) => (r * N + c) * 3;
      const spring = (a, b, rLen) => {
        const dx = pos[b] - pos[a];
        const dy = pos[b + 1] - pos[a + 1];
        const dz = pos[b + 2] - pos[a + 2];
        const dist = Math.hypot(dx, dy, dz) || 0.0001;
        const f = ((dist - rLen) / dist) * k;
        vel[a] += dx * f; vel[a + 1] += dy * f; vel[a + 2] += dz * f;
        vel[b] -= dx * f; vel[b + 1] -= dy * f; vel[b + 2] -= dz * f;
      };
      for (let r = 0; r < N; r++) {
        for (let c = 0; c < N; c++) {
          const i0 = idx(r, c);
          if (r + 1 < N) spring(i0, idx(r + 1, c), rest);
          if (c + 1 < N) spring(i0, idx(r, c + 1), rest);
        }
      }
      for (let r = 0; r < N; r++) {
        for (let c = 0; c < N; c++) {
          const pinned = (r === 0 || r === N - 1) && (c === 0 || c === N - 1);
          const i0 = idx(r, c);
          if (pinned) {
            vel[i0] = 0; vel[i0 + 1] = 0; vel[i0 + 2] = 0;
            continue;
          }
          vel[i0 + 1] += g;
          vel[i0] *= dmp; vel[i0 + 1] *= dmp; vel[i0 + 2] *= dmp;
          pos[i0] += vel[i0]; pos[i0 + 1] += vel[i0 + 1]; pos[i0 + 2] += vel[i0 + 2];
        }
      }
      sim.ptsGeo.attributes.position.needsUpdate = true;
      const lp = sim.lineGeo.attributes.position.array;
      let li = 0;
      for (let r = 0; r < N; r++) {
        for (let c = 0; c < N; c++) {
          const a = idx(r, c);
          if (r + 1 < N) {
            const b = idx(r + 1, c);
            lp[li++] = pos[a]; lp[li++] = pos[a + 1]; lp[li++] = pos[a + 2];
            lp[li++] = pos[b]; lp[li++] = pos[b + 1]; lp[li++] = pos[b + 2];
          }
          if (c + 1 < N) {
            const b = idx(r, c + 1);
            lp[li++] = pos[a]; lp[li++] = pos[a + 1]; lp[li++] = pos[a + 2];
            lp[li++] = pos[b]; lp[li++] = pos[b + 1]; lp[li++] = pos[b + 2];
          }
        }
      }
      sim.lineGeo.attributes.position.needsUpdate = true;
    }

    if (state.attrDirty && state.attrPos) {
      const ax = state.attrPos.x;
      const az = state.attrPos.z;
      const s = state.attrStrength || 2.0;
      for (const c of state.attrCircles) {
        const d = Math.hypot(c.x - ax, c.z - az);
        const r = Math.min(0.48, Math.max(0.12, 0.12 + (0.18 * s) / (1.0 + d * 0.75)));
        c.mesh.scale.set(r, 1, r);
      }
      for (const b of state.attrBoxes) {
        const d = Math.hypot(b.x - ax, b.z - az);
        const sy = Math.min(3.8, Math.max(0.25, 0.3 + (s * 1.35) / (1.0 + d * 0.85)));
        b.mesh.scale.y = sy;
      }
      state.attrDirty = false;
    }

    state.renderer.render(state.scene, state.camera);
  }

  window.__rhinoViewport = {
    init(canvasId, isLight, reducedMotion) {
      if (state.initialized || typeof THREE === "undefined") return;
      const canvas = document.getElementById(canvasId);
      if (!canvas) return;

      state.isLight = !!isLight;
      state.reducedMotion = !!reducedMotion;
      const pal = themePalette(state.isLight);

      const renderer = new THREE.WebGLRenderer({ canvas, antialias: true, alpha: false });
      renderer.setPixelRatio(Math.min(window.devicePixelRatio || 1, 1.5));
      renderer.setSize(window.innerWidth, window.innerHeight, false);

      const scene = new THREE.Scene();
      scene.background = new THREE.Color(pal.bg);
      scene.fog = new THREE.FogExp2(pal.bg, 0.022);

      const camera = new THREE.PerspectiveCamera(42, window.innerWidth / window.innerHeight, 0.1, 140);
      state.renderer = renderer;
      state.scene = scene;
      state.camera = camera;
      updateCamera();

      const amb = new THREE.AmbientLight(pal.ambient, 0.72);
      const dir = new THREE.DirectionalLight(pal.dir, 0.85);
      dir.position.set(8, 14, 10);
      scene.add(amb, dir);

      const grid = new THREE.GridHelper(36, 36, pal.gridMain, pal.gridSub);
      grid.position.y = 0;
      scene.add(grid);
      state.grid = grid;

      // Faint drifting point grid when nothing is wired
      const pts = [];
      for (let ix = -7; ix <= 7; ix++) {
        for (let iz = -7; iz <= 7; iz++) {
          pts.push(ix * 1.1, 0.2 + ((Math.abs(ix * iz) % 3) * 0.25), iz * 1.1);
        }
      }
      const pGeo = new THREE.BufferGeometry();
      pGeo.setAttribute("position", new THREE.Float32BufferAttribute(pts, 3));
      const pMat = new THREE.PointsMaterial({ color: pal.drift, size: 0.08, transparent: true, opacity: 0.48 });
      const drift = new THREE.Points(pGeo, pMat);
      scene.add(drift);
      state.driftPoints = drift;

      const rootGroup = new THREE.Group();
      scene.add(rootGroup);
      state.rootGroup = rootGroup;

      window.addEventListener("resize", () => {
        if (!state.renderer || !state.camera) return;
        state.camera.aspect = window.innerWidth / window.innerHeight;
        state.camera.updateProjectionMatrix();
        state.renderer.setSize(window.innerWidth, window.innerHeight, false);
      });

      state.initialized = true;
      if (!state.paused) {
        state.rafId = requestAnimationFrame(animate);
      }
    },

    updateState(kindsJson, count, twist, height) {
      if (!state.initialized) return;
      try {
        state.activeKinds = JSON.parse(kindsJson) || [];
      } catch {
        state.activeKinds = [];
      }
      state.params = { count, twist, height };
      rebuildActiveGeometries();
    },

    orbitDelta(dx, dy) {
      if (state.activeHandle) return;
      state.orbit.theta -= dx * 0.007;
      state.orbit.phi = Math.max(0.20, Math.min(1.50, state.orbit.phi - dy * 0.007));
      updateCamera();
    },

    zoomDelta(delta) {
      if (!state.initialized || state.activeHandle) return;
      const factor = delta > 0 ? 1.12 : 0.89;
      state.orbit.radius = Math.max(2.5, Math.min(60.0, state.orbit.radius * factor));
      updateCamera();
    },

    pointerDown3d(cx, cy, shiftKey) {
      if (!state.initialized || !state.camera || state.handles.length === 0) return false;
      if (!state.raycaster) state.raycaster = new THREE.Raycaster();
      const ndc = new THREE.Vector2((cx / window.innerWidth) * 2 - 1, -(cy / window.innerHeight) * 2 + 1);
      state.raycaster.setFromCamera(ndc, state.camera);
      const hits = state.raycaster.intersectObjects(state.handles, false);
      if (hits.length === 0) return false;
      const hitObj = hits[0].object;
      state.activeHandle = hitObj;
      if (!state.dragPlane) state.dragPlane = new THREE.Plane();
      if (shiftKey) {
        const dir = new THREE.Vector3();
        state.camera.getWorldDirection(dir);
        dir.y = 0;
        if (dir.lengthSq() < 0.001) dir.set(0, 0, 1);
        dir.normalize();
        state.dragPlane.setFromNormalAndCoplanarPoint(dir, hitObj.position);
      } else {
        state.dragPlane.setFromNormalAndCoplanarPoint(new THREE.Vector3(0, 1, 0), hitObj.position);
      }
      return true;
    },

    pointerMove3d(cx, cy, shiftKey) {
      if (!state.activeHandle || !state.camera || !state.raycaster || !state.dragPlane) return false;
      const ndc = new THREE.Vector2((cx / window.innerWidth) * 2 - 1, -(cy / window.innerHeight) * 2 + 1);
      state.raycaster.setFromCamera(ndc, state.camera);
      const pt = new THREE.Vector3();
      if (!state.raycaster.ray.intersectPlane(state.dragPlane, pt)) return true;
      const h = state.activeHandle;
      if (shiftKey) {
        h.position.y = Math.max(0.05, Math.min(8.0, pt.y));
      } else {
        h.position.x = Math.max(-12.0, Math.min(12.0, pt.x));
        h.position.z = Math.max(-12.0, Math.min(12.0, pt.z));
      }
      if (h.userData.visual) {
        h.userData.visual.position.copy(h.position);
      }
      if (h.userData.kind === "bouncy" && state.bouncySim) {
        const idx = h.userData.vIdx;
        state.bouncySim.pos[idx] = h.position.x;
        state.bouncySim.pos[idx + 1] = h.position.y;
        state.bouncySim.pos[idx + 2] = h.position.z;
        state.bouncySim.vel[idx] = 0;
        state.bouncySim.vel[idx + 1] = 0;
        state.bouncySim.vel[idx + 2] = 0;
      } else if (h.userData.kind === "attractor") {
        if (!state.attrPos) state.attrPos = new THREE.Vector3();
        state.attrPos.copy(h.position);
        state.attrDirty = true;
        if (typeof window.__ghSyncPoint === "function") {
          window.__ghSyncPoint(h.position.x, h.position.y, h.position.z);
        }
      }
      return true;
    },

    pointerUp3d() {
      const wasActive = !!state.activeHandle;
      state.activeHandle = null;
      return wasActive;
    },

    setPaused(paused) {
      const next = !!paused;
      if (state.paused === next) return;
      state.paused = next;
      if (next) {
        if (state.rafId) {
          cancelAnimationFrame(state.rafId);
          state.rafId = 0;
        }
      } else if (state.initialized) {
        state.rafId = requestAnimationFrame(animate);
      }
    },

    setTheme(isLight) {
      state.isLight = !!isLight;
      if (!state.initialized) return;
      const pal = themePalette(state.isLight);
      state.scene.background = new THREE.Color(pal.bg);
      state.scene.fog = new THREE.FogExp2(pal.bg, 0.022);
      if (state.grid) {
        state.scene.remove(state.grid);
        const grid = new THREE.GridHelper(36, 36, pal.gridMain, pal.gridSub);
        state.scene.add(grid);
        state.grid = grid;
      }
      if (state.driftPoints) {
        state.driftPoints.material.color.setHex(pal.drift);
      }
      rebuildActiveGeometries();
    },

    setModelConfig(key, visible, count, twist, height) {
      const cfg = { visible: !!visible, count: Number(count), twist: Number(twist), height: Number(height) };
      if (key === "planes") {
        state.modelConfigs["certs"] = cfg;
        state.modelConfigs["copyrights"] = cfg;
        state.modelConfigs["book"] = cfg;
      } else {
        state.modelConfigs[key] = cfg;
      }
      if (state.initialized) rebuildActiveGeometries();
    },

    isolateModel(key, count, twist, height) {
      const targetKind = key === "planes" ? "certs" : key;
      if (state.ghGroup) {
        clearGroup(state.ghGroup);
      }
      const allKinds = ["projects", "experience", "skills", "education", "certs", "copyrights", "book", "competitions"];
      for (const k of allKinds) {
        if (k === targetKind) {
          state.modelConfigs[k] = {
            visible: true,
            count: Number(count),
            twist: Number(twist),
            height: Number(height),
          };
        } else {
          const prev = state.modelConfigs[k] || { count: 8, twist: 0.35, height: 1.0 };
          state.modelConfigs[k] = { ...prev, visible: false };
        }
      }
      state.activeKinds = [targetKind];
      if (state.initialized) {
        rebuildActiveGeometries();
        this.focusModel(key);
      }
    },

    focusModel(key) {
      if (!state.initialized) return;
      const targetKind = key === "planes" ? "certs" : key;
      const entry = state.groups.get(targetKind);
      let targetObj = entry ? entry.group : null;
      if (!targetObj && state.ghGroup && state.ghGroup.children.length > 0) {
        targetObj = state.ghGroup;
      }
      if (!targetObj && state.rootGroup && state.rootGroup.children.length > 0) {
        targetObj = state.rootGroup;
      }
      let toTX = 0;
      let toTY = 1.0;
      let toTZ = 0;
      let toRadius = 11.5;
      if (targetObj) {
        const prevScale = targetObj.scale.clone();
        if (prevScale.x < 0.99) targetObj.scale.set(1, 1, 1);
        const box = new THREE.Box3().setFromObject(targetObj);
        targetObj.scale.copy(prevScale);
        if (!box.isEmpty()) {
          const center = new THREE.Vector3();
          const size = new THREE.Vector3();
          box.getCenter(center);
          box.getSize(size);
          toTX = center.x;
          toTY = center.y;
          toTZ = center.z;
          const maxDim = Math.max(size.x, size.y, size.z, 2.2);
          toRadius = Math.max(3.5, Math.min(55.0, maxDim * 1.75));
        } else if (entry) {
          toTX = entry.targetX;
        }
      }
      state.camTween = {
        start: performance.now(),
        dur: 480,
        fromTheta: state.orbit.theta,
        fromPhi: state.orbit.phi,
        fromRadius: state.orbit.radius,
        fromTX: state.orbit.targetX,
        fromTY: state.orbit.targetY,
        fromTZ: state.orbit.targetZ,
        toTheta: state.orbit.theta,
        toPhi: 0.96,
        toRadius,
        toTX,
        toTY,
        toTZ,
      };
    },

    updateGhSandbox(payloadJson) {
      if (!state.initialized) return;
      let data = null;
      try {
        data = JSON.parse(payloadJson);
      } catch {
        return;
      }

      // Clear CV groups when in GH sandbox mode
      for (const [, entry] of state.groups.entries()) {
        clearGroup(entry.group);
        state.rootGroup.remove(entry.group);
      }
      state.groups.clear();

      if (!state.ghGroup) {
        state.ghGroup = new THREE.Group();
        state.rootGroup.add(state.ghGroup);
      }
      clearGroup(state.ghGroup);
      state.bouncySim = null;
      state.handles = [];
      state.activeHandle = null;
      state.attrCircles = [];
      state.attrBoxes = [];
      state.attrStrength = data.attrStrength || 2.0;
      state.attrDirty = false;

      const isLight = state.isLight;
      const ptColor = isLight ? 0xd97706 : 0xfbbf24;
      const boxColor = isLight ? 0x0284c7 : 0x38bdf8;
      const waffleColor = isLight ? 0x059669 : 0x34d399;

      if (data.points && data.points.length > 0) {
        const pts = [];
        for (const p of data.points) {
          pts.push(p[0], p[1], p[2]);
        }
        const geo = new THREE.BufferGeometry();
        geo.setAttribute("position", new THREE.Float32BufferAttribute(pts, 3));
        const mat = new THREE.PointsMaterial({ color: ptColor, size: 0.16 });
        state.ghGroup.add(new THREE.Points(geo, mat));
      }

      if (data.boxes && data.boxes.length > 0) {
        const mat = new THREE.MeshStandardMaterial({
          color: boxColor,
          roughness: 0.35,
          metalness: 0.15,
          transparent: true,
          opacity: 0.78,
        });
        const edgeMat = new THREE.LineBasicMaterial({ color: boxColor });
        for (const b of data.boxes) {
          if (b.attr) {
            const geo = new THREE.BoxGeometry(b.sx, 1.0, b.sz);
            geo.translate(0, 0.5, 0);
            const mesh = new THREE.Mesh(geo, mat);
            mesh.position.set(b.x, b.y, b.z);
            mesh.scale.y = b.sy;
            mesh.add(new THREE.LineSegments(new THREE.EdgesGeometry(geo), edgeMat));
            state.ghGroup.add(mesh);
            state.attrBoxes.push({ mesh, x: b.x, z: b.z });
          } else {
            const geo = new THREE.BoxGeometry(b.sx, b.sy, b.sz);
            const mesh = new THREE.Mesh(geo, mat);
            mesh.position.set(b.x, b.y + b.sy * 0.5, b.z);
            mesh.add(new THREE.LineSegments(new THREE.EdgesGeometry(geo), edgeMat));
            state.ghGroup.add(mesh);
          }
        }
      }

      if (data.lines && data.lines.length > 0) {
        const linePts = [];
        for (const seg of data.lines) {
          linePts.push(seg[0], seg[1], seg[2], seg[3], seg[4], seg[5]);
        }
        const geo = new THREE.BufferGeometry();
        geo.setAttribute("position", new THREE.Float32BufferAttribute(linePts, 3));
        const mat = new THREE.LineBasicMaterial({ color: boxColor });
        state.ghGroup.add(new THREE.LineSegments(geo, mat));
      }

      if (data.circles && data.circles.length > 0) {
        const cMat = new THREE.LineBasicMaterial({ color: waffleColor });
        const segs = 28;
        const unitPts = [];
        for (let i = 0; i <= segs; i++) {
          const a = (i / segs) * Math.PI * 2;
          unitPts.push(new THREE.Vector3(Math.cos(a), 0, Math.sin(a)));
        }
        const unitGeo = new THREE.BufferGeometry().setFromPoints(unitPts);
        for (const c of data.circles) {
          if (c.attr) {
            const line = new THREE.Line(unitGeo, cMat);
            line.position.set(c.x, c.y, c.z);
            line.scale.set(c.r, 1, c.r);
            state.ghGroup.add(line);
            state.attrCircles.push({ mesh: line, x: c.x, z: c.z });
          } else {
            const pts = [];
            for (let i = 0; i <= segs; i++) {
              const a = (i / segs) * Math.PI * 2;
              pts.push(new THREE.Vector3(c.x + Math.cos(a) * c.r, c.y, c.z + Math.sin(a) * c.r));
            }
            const geo = new THREE.BufferGeometry().setFromPoints(pts);
            state.ghGroup.add(new THREE.Line(geo, cMat));
          }
        }
      }

      if (data.lofts && data.lofts.length > 0) {
        const lMat = new THREE.MeshStandardMaterial({
          color: boxColor,
          roughness: 0.32,
          metalness: 0.14,
          side: THREE.DoubleSide,
          transparent: true,
          opacity: 0.72,
        });
        const ringMat = new THREE.LineBasicMaterial({ color: waffleColor });
        for (const lf of data.lofts) {
          const radii = lf.radii && lf.radii.length >= 2 ? lf.radii : [lf.r1, lf.r2];
          const levels = 12;
          const segs = 28;
          const verts = [];
          const indices = [];
          for (let lv = 0; lv <= levels; lv++) {
            const t = lv / levels;
            const y = t * lf.h;
            const fIdx = t * (radii.length - 1);
            const i0 = Math.floor(fIdx);
            const i1 = Math.min(radii.length - 1, i0 + 1);
            const ft = fIdx - i0;
            const r = radii[i0] * (1 - ft) + radii[i1] * ft;
            const twist = t * 0.65;
            const ringPts = [];
            for (let s = 0; s <= segs; s++) {
              const a = (s / segs) * Math.PI * 2 + twist;
              const vx = lf.x + Math.cos(a) * r;
              const vz = lf.z + Math.sin(a) * r;
              verts.push(vx, y, vz);
              if (lv % 3 === 0) ringPts.push(new THREE.Vector3(vx, y, vz));
            }
            if (lv % 3 === 0) {
              state.ghGroup.add(new THREE.Line(new THREE.BufferGeometry().setFromPoints(ringPts), ringMat));
            }
          }
          const stride = segs + 1;
          for (let lv = 0; lv < levels; lv++) {
            for (let s = 0; s < segs; s++) {
              const a = lv * stride + s;
              const b = a + 1;
              const c = (lv + 1) * stride + s;
              const d = c + 1;
              indices.push(a, c, b, b, c, d);
            }
          }
          const geo = new THREE.BufferGeometry();
          geo.setAttribute("position", new THREE.Float32BufferAttribute(verts, 3));
          geo.setIndex(indices);
          geo.computeVertexNormals();
          state.ghGroup.add(new THREE.Mesh(geo, lMat));
        }
      }

      if (data.waffle && data.waffle > 0) {
        const mat = new THREE.MeshStandardMaterial({
          color: waffleColor,
          roughness: 0.4,
          transparent: true,
          opacity: 0.72,
        });
        const n = Math.min(12, Math.max(3, data.waffle));
        for (let i = 0; i < n; i++) {
          const t = (i / (n - 1) - 0.5) * 4.0;
          const h = 1.2 + 0.6 * Math.cos(t);
          const gx = new THREE.BoxGeometry(4.0, h, 0.06);
          const mx = new THREE.Mesh(gx, mat);
          mx.position.set(0, h * 0.5, t);
          state.ghGroup.add(mx);
          const gz = new THREE.BoxGeometry(0.06, h, 4.0);
          const mz = new THREE.Mesh(gz, mat);
          mz.position.set(t, h * 0.5, 0);
          state.ghGroup.add(mz);
        }
      }

      if (data.voronoi) {
        const seedsCount = Math.min(28, Math.max(4, data.voronoi.seeds || 14));
        const pad = Math.min(0.45, Math.max(0.02, data.voronoi.pad || 0.14));
        const cellH = Math.min(2.8, Math.max(0.15, data.voronoi.height || 0.85));
        const bound = 3.1;
        const seeds = [];
        for (let i = 0; i < seedsCount; i++) {
          const sx = Math.sin(i * 12.9898 + 1.2) * 43758.5453;
          const sz = Math.sin(i * 78.233 + 3.7) * 43758.5453;
          seeds.push([
            ((sx - Math.floor(sx)) * 2 - 1) * (bound - 0.35),
            ((sz - Math.floor(sz)) * 2 - 1) * (bound - 0.35),
          ]);
        }
        const clipHalfPlane = (poly, ax, az, nx, nz, cVal) => {
          const out = [];
          for (let i = 0; i < poly.length; i++) {
            const p1 = poly[i];
            const p2 = poly[(i + 1) % poly.length];
            const d1 = p1[0] * nx + p1[1] * nz - cVal;
            const d2 = p2[0] * nx + p2[1] * nz - cVal;
            if (d1 <= 0) out.push(p1);
            if ((d1 <= 0 && d2 > 0) || (d1 > 0 && d2 <= 0)) {
              const t = d1 / (d1 - d2);
              out.push([p1[0] + (p2[0] - p1[0]) * t, p1[1] + (p2[1] - p1[1]) * t]);
            }
          }
          return out;
        };
        const vMat = new THREE.MeshStandardMaterial({
          color: boxColor,
          roughness: 0.32,
          metalness: 0.18,
          transparent: true,
          opacity: 0.8,
        });
        const vEdgeMat = new THREE.LineBasicMaterial({ color: waffleColor });
        for (let i = 0; i < seeds.length; i++) {
          let poly = [[-bound, -bound], [bound, -bound], [bound, bound], [-bound, bound]];
          const si = seeds[i];
          for (let j = 0; j < seeds.length; j++) {
            if (i === j) continue;
            const sj = seeds[j];
            const nx = sj[0] - si[0];
            const nz = sj[1] - si[1];
            const mx = (si[0] + sj[0]) * 0.5;
            const mz = (si[1] + sj[1]) * 0.5;
            const cVal = mx * nx + mz * nz;
            poly = clipHalfPlane(poly, mx, mz, nx, nz, cVal);
            if (poly.length < 3) break;
          }
          if (poly.length < 3) continue;
          let cx = 0, cz = 0;
          for (const p of poly) { cx += p[0]; cz += p[1]; }
          cx /= poly.length; cz /= poly.length;
          const shape = new THREE.Shape();
          poly.forEach((p, idx) => {
            const px = cx + (p[0] - cx) * (1 - pad);
            const pz = cz + (p[1] - cz) * (1 - pad);
            if (idx === 0) shape.moveTo(px, pz);
            else shape.lineTo(px, pz);
          });
          shape.closePath();
          const hVar = cellH * (0.65 + ((i * 5) % 4) * 0.18);
          const geo = new THREE.ExtrudeGeometry(shape, { depth: hVar, bevelEnabled: false });
          geo.rotateX(-Math.PI / 2);
          const mesh = new THREE.Mesh(geo, vMat);
          mesh.add(new THREE.LineSegments(new THREE.EdgesGeometry(geo), vEdgeMat));
          state.ghGroup.add(mesh);
        }
      }

      if (data.jaali) {
        const courses = Math.min(14, Math.max(3, data.jaali.courses || 8));
        const amp = data.jaali.amp ?? 0.65;
        const gap = data.jaali.gap ?? 0.18;
        const cols = 10;
        const bMat = new THREE.MeshStandardMaterial({
          color: isLight ? 0xc2410c : 0xfb923c,
          roughness: 0.52,
          metalness: 0.08,
        });
        const bEdge = new THREE.LineBasicMaterial({ color: isLight ? 0x7c2d12 : 0xfed7aa });
        const stepX = 0.62 + gap;
        const stepY = 0.34;
        const bGeo = new THREE.BoxGeometry(0.56, 0.28, 0.26);
        for (let r = 0; r < courses; r++) {
          const offset = (r % 2) * (stepX * 0.5);
          for (let c = 0; c < cols; c++) {
            const x = (c - (cols - 1) * 0.5) * stepX + offset - stepX * 0.25;
            const y = r * stepY + 0.16;
            const z = Math.sin(x * 0.38) * 0.65;
            const mesh = new THREE.Mesh(bGeo, bMat);
            mesh.position.set(x, y, z);
            mesh.rotation.y = Math.sin(c * 0.55 + r * 0.75) * amp;
            mesh.add(new THREE.LineSegments(new THREE.EdgesGeometry(bGeo), bEdge));
            state.ghGroup.add(mesh);
          }
        }
      }

      if (data.bouncy) {
        const N = 7;
        const rest = 0.85;
        const pos = new Float32Array(N * N * 3);
        const vel = new Float32Array(N * N * 3);
        for (let r = 0; r < N; r++) {
          for (let c = 0; c < N; c++) {
            const i0 = (r * N + c) * 3;
            pos[i0] = (c - (N - 1) * 0.5) * rest;
            pos[i0 + 1] = 2.6;
            pos[i0 + 2] = (r - (N - 1) * 0.5) * rest;
          }
        }
        const ptsGeo = new THREE.BufferGeometry();
        ptsGeo.setAttribute("position", new THREE.BufferAttribute(pos, 3));
        const ptsMat = new THREE.PointsMaterial({ color: ptColor, size: 0.18 });
        state.ghGroup.add(new THREE.Points(ptsGeo, ptsMat));

        const segCount = (N - 1) * N * 2;
        const lineArr = new Float32Array(segCount * 6);
        const lineGeo = new THREE.BufferGeometry();
        lineGeo.setAttribute("position", new THREE.BufferAttribute(lineArr, 3));
        const lineMat = new THREE.LineBasicMaterial({ color: boxColor });
        state.ghGroup.add(new THREE.LineSegments(lineGeo, lineMat));

        state.bouncySim = {
          n: N,
          pos,
          vel,
          rest,
          stiff: data.bouncy.stiff || 0.45,
          grav: data.bouncy.grav ?? 0.35,
          damp: data.bouncy.damp || 0.92,
          ptsGeo,
          lineGeo,
        };

        // Draggable orange 3D control handles on 4 corners + center vertex
        const handleCoords = [[0, 0], [0, N - 1], [N - 1, 0], [N - 1, N - 1], [3, 3]];
        const hVisGeo = new THREE.SphereGeometry(0.18, 12, 12);
        const hHitGeo = new THREE.SphereGeometry(0.55, 8, 8);
        const hVisMat = new THREE.MeshBasicMaterial({ color: 0xf97316 });
        const hHitMat = new THREE.MeshBasicMaterial({ visible: false });
        for (const [hr, hc] of handleCoords) {
          const vIdx = (hr * N + hc) * 3;
          const vis = new THREE.Mesh(hVisGeo, hVisMat);
          vis.position.set(pos[vIdx], pos[vIdx + 1], pos[vIdx + 2]);
          const hit = new THREE.Mesh(hHitGeo, hHitMat);
          hit.position.copy(vis.position);
          hit.userData = { kind: "bouncy", vIdx, visual: vis };
          state.ghGroup.add(vis, hit);
          state.handles.push(hit);
        }
      }

      if (data.anemone) {
        const iters = Math.min(8, Math.max(2, data.anemone.iters || 6));
        const scl = Math.min(0.88, Math.max(0.45, data.anemone.scale || 0.76));
        const tws = data.anemone.twist ?? 0.55;
        const linePts = [];
        const tipPts = [];
        const branch = (x, y, z, dx, dy, dz, len, depth) => {
          const nx = x + dx * len;
          const ny = Math.min(5.5, y + dy * len);
          const nz = z + dz * len;
          linePts.push(x, y, z, nx, ny, nz);
          tipPts.push(nx, ny, nz);
          if (depth <= 1) return;
          const nLen = len * scl;
          const c = Math.cos(tws);
          const s = Math.sin(tws);
          const d1x = dx * c - dz * s + 0.32;
          const d1z = dx * s + dz * c + 0.18;
          const l1 = Math.hypot(d1x, dy + 0.8, d1z);
          branch(nx, ny, nz, d1x / l1, (dy + 0.8) / l1, d1z / l1, nLen, depth - 1);
          const d2x = dx * c + dz * s - 0.32;
          const d2z = -dx * s + dz * c - 0.18;
          const l2 = Math.hypot(d2x, dy + 0.75, d2z);
          branch(nx, ny, nz, d2x / l2, (dy + 0.75) / l2, d2z / l2, nLen, depth - 1);
        };
        branch(0, 0, 0, 0, 1, 0, 1.25, Math.min(6, iters));
        const bGeo = new THREE.BufferGeometry();
        bGeo.setAttribute("position", new THREE.Float32BufferAttribute(linePts, 3));
        state.ghGroup.add(new THREE.LineSegments(bGeo, new THREE.LineBasicMaterial({ color: waffleColor })));
        const tGeo = new THREE.BufferGeometry();
        tGeo.setAttribute("position", new THREE.Float32BufferAttribute(tipPts, 3));
        state.ghGroup.add(new THREE.Points(tGeo, new THREE.PointsMaterial({ color: ptColor, size: 0.15 })));
      }

      if (data.attractor && Array.isArray(data.attractor)) {
        const [ax, ay, az] = data.attractor;
        state.attrPos = new THREE.Vector3(ax, ay, az);
        const vis = new THREE.Mesh(new THREE.SphereGeometry(0.22, 14, 14), new THREE.MeshBasicMaterial({ color: 0xf97316 }));
        vis.position.set(ax, ay, az);
        const hit = new THREE.Mesh(new THREE.SphereGeometry(0.6, 8, 8), new THREE.MeshBasicMaterial({ visible: false }));
        hit.position.copy(vis.position);
        hit.userData = { kind: "attractor", visual: vis };
        state.ghGroup.add(vis, hit);
        state.handles.push(hit);
      } else {
        state.attrPos = null;
      }

      if (state.driftPoints) {
        state.driftPoints.visible =
          (!data.points || data.points.length === 0) &&
          (!data.boxes || data.boxes.length === 0) &&
          (!data.circles || data.circles.length === 0) &&
          (!data.lofts || data.lofts.length === 0) &&
          (!data.waffle || data.waffle === 0) &&
          !data.voronoi &&
          !data.jaali &&
          !data.bouncy &&
          !data.anemone;
      }
    },
  };
})();
