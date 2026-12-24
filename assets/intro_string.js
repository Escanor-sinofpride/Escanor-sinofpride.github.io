// Matter.js physics simulation for the Page 1 "Pull me" rope only.
(function () {
  let engine = null;
  let nodes = [];
  let handle = null;
  let anchor = { x: 800, y: 0 };
  let restY = 340;
  let segLen = 42;
  let dragging = false;
  let dragTarget = { x: 800, y: 340 };
  let triggered = false;

  function init(ax, ry) {
    destroy();
    if (typeof Matter === "undefined") return;
    const { Engine, Bodies, Constraint, Composite } = Matter;
    engine = Engine.create({
      gravity: { x: 0, y: 1.45, scale: 0.001 },
      positionIterations: 10,
      velocityIterations: 8,
      constraintIterations: 4,
    });
    anchor = { x: ax, y: 0 };
    restY = ry;
    triggered = false;
    dragging = false;

    const segments = 8;
    segLen = ry / segments;
    nodes = [];
    let prev = null;
    for (let i = 0; i <= segments; i++) {
      const isTop = i === 0;
      const isBottom = i === segments;
      const body = Bodies.circle(ax, i * segLen, isBottom ? 18 : 5, {
        isStatic: isTop,
        frictionAir: 0.16,
        restitution: 0.05,
        density: isBottom ? 0.01 : 0.0025,
      });
      nodes.push(body);
      Composite.add(engine.world, body);
      if (prev) {
        const c = Constraint.create({
          bodyA: prev,
          bodyB: body,
          length: segLen,
          stiffness: 0.94,
          damping: 0.42,
        });
        Composite.add(engine.world, c);
      }
      prev = body;
    }
    handle = nodes[nodes.length - 1];
  }

  function resize(ax, ry) {
    if (!engine || nodes.length === 0) {
      init(ax, ry);
      return;
    }
    anchor = { x: ax, y: 0 };
    restY = ry;
    segLen = ry / (nodes.length - 1);
    Matter.Body.setPosition(nodes[0], { x: ax, y: 0 });
  }

  function startDrag(x, y) {
    dragging = true;
    dragTarget = { x, y };
  }

  function moveDrag(x, y) {
    if (!dragging) return;
    dragTarget = { x, y };
  }

  function endDrag() {
    if (!dragging) return false;
    dragging = false;
    if (handle && handle.position.y - restY > 60) {
      triggered = true;
      return true;
    }
    return false;
  }

  function triggerPull() {
    triggered = true;
    if (handle) {
      Matter.Body.setVelocity(handle, { x: 0, y: 16 });
    }
  }

  function step(dtMs) {
    if (!engine || nodes.length === 0) {
      return [anchor.x, 0, anchor.x, restY, 0, 0, 0];
    }
    if (dragging && handle) {
      const clampedY = Math.max(dragTarget.y, 48);
      const dx = Math.max(-42, Math.min(42, dragTarget.x - handle.position.x));
      const dy = Math.max(-42, Math.min(42, clampedY - handle.position.y));
      Matter.Body.setPosition(handle, {
        x: handle.position.x + dx,
        y: handle.position.y + dy,
      });
      Matter.Body.setVelocity(handle, { x: 0, y: 0 });
    }
    if (triggered && handle) {
      Matter.Body.setVelocity(handle, {
        x: (anchor.x - handle.position.x) * 0.25,
        y: (restY + 115 - handle.position.y) * 0.28,
      });
    }

    Matter.Engine.update(engine, Math.min(Math.max(dtMs, 8), 28));

    const maxSeg = segLen * 1.28;
    for (let pass = 0; pass < 2; pass++) {
      for (let i = 1; i < nodes.length; i++) {
        const a = nodes[i - 1].position;
        const b = nodes[i].position;
        const dx = b.x - a.x;
        const dy = b.y - a.y;
        const d = Math.hypot(dx, dy);
        if (d > maxSeg && d > 0.001) {
          const pull = (d - maxSeg) / d;
          Matter.Body.setPosition(nodes[i], {
            x: b.x - dx * pull * 0.85,
            y: b.y - dy * pull * 0.85,
          });
        }
      }
    }

    let totalLen = 0;
    const out = [];
    for (let i = 0; i < nodes.length; i++) {
      const p = nodes[i].position;
      out.push(p.x, p.y);
      if (i > 0) {
        const prevP = nodes[i - 1].position;
        totalLen += Math.hypot(p.x - prevP.x, p.y - prevP.y);
      }
    }
    const hx = handle ? handle.position.x : anchor.x;
    const hy = handle ? handle.position.y : restY;
    const prev = nodes.length >= 2 ? nodes[nodes.length - 2].position : anchor;
    const rawAngle = Math.atan2(hx - prev.x, -(hy - prev.y)) * (180 / Math.PI) * 0.4;
    const angleDeg = Math.max(-28, Math.min(28, rawAngle));
    const tension = Math.max(0, Math.min(1, (totalLen - restY) / 90));
    out.push(hx, hy, angleDeg, tension, triggered ? 1 : 0);
    return out;
  }

  function destroy() {
    if (engine && typeof Matter !== "undefined") {
      Matter.World.clear(engine.world, false);
      Matter.Engine.clear(engine);
    }
    engine = null;
    nodes = [];
    handle = null;
    dragging = false;
    triggered = false;
  }

  window.IntroString = {
    init,
    resize,
    startDrag,
    moveDrag,
    endDrag,
    triggerPull,
    step,
    destroy,
  };
})();
