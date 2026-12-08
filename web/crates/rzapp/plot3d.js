// Interactive 2D/3D political-space chart powered by Plotly (vendored).
// Rust calls window.rzCloudRender(pointsJson, optsJson); clicking a point calls window.rzOnSelect(id).
(function () {
  const COLORS = {
    hoch: "#34d399",
    mittel: "#fbbf24",
    niedrig: "#60a5fa",
    ohne: "#94a3b8",
  };

  const AXIS_META = {
    lr: { title: "Links ↔ Rechts", low: "links", high: "rechts" },
    la: { title: "Liberal ↔ Autoritär", low: "liberal", high: "autoritär" },
    ki: { title: "Kollektiv ↔ Individualistisch", low: "kollektiv", high: "individualistisch" },
  };

  const MODE_2D = {
    lr_la: {
      xKey: "x", yKey: "y",
      xAxis: AXIS_META.lr, yAxis: AXIS_META.la,
      quadrants: [
        { x: -2.52, y: -2.48, text: "links · liberal", align: "left" },
        { x: 2.52, y: -2.48, text: "rechts · liberal", align: "right" },
        { x: -2.52, y: 2.48, text: "links · autoritär", align: "left" },
        { x: 2.52, y: 2.48, text: "rechts · autoritär", align: "right" },
      ],
    },
    lr_ki: {
      xKey: "x", yKey: "z",
      xAxis: AXIS_META.lr, yAxis: AXIS_META.ki,
      quadrants: [
        { x: -2.52, y: -2.48, text: "links · kollektiv", align: "left" },
        { x: 2.52, y: -2.48, text: "rechts · kollektiv", align: "right" },
        { x: -2.52, y: 2.48, text: "links · individualistisch", align: "left" },
        { x: 2.52, y: 2.48, text: "rechts · individualistisch", align: "right" },
      ],
    },
    la_ki: {
      xKey: "y", yKey: "z",
      xAxis: AXIS_META.la, yAxis: AXIS_META.ki,
      quadrants: [
        { x: -2.52, y: -2.48, text: "liberal · kollektiv", align: "left" },
        { x: 2.52, y: -2.48, text: "autoritär · kollektiv", align: "right" },
        { x: -2.52, y: 2.48, text: "liberal · individualistisch", align: "left" },
        { x: 2.52, y: 2.48, text: "autoritär · individualistisch", align: "right" },
      ],
    },
  };

  function esc(s) {
    return String(s).replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" }[c]));
  }

  function shortName(full) {
    const parts = String(full || "").trim().split(/\s+/);
    if (parts.length <= 1) return full;
    const last = parts[parts.length - 1];
    // Handle particles like "zu Guttenberg", "von der Leyen", "de Masi"
    if (parts.length >= 3 && /^(zu|von|van|de|la|der|graf)$/i.test(parts[parts.length - 2])) {
      return parts[parts.length - 2] + " " + last;
    }
    return last;
  }

  // Gentle proximity nudging for continuous float coordinates (keeps distinct points exact,
  // only nudges near-identical pairs apart so markers and labels stay readable).
  function spread2D(points, xKey, yKey, spread) {
    const arr = points.map((p) => ({ id: p.id, name: p.name, x: p[xKey], y: p[yKey] }));
    if (spread && arr.length > 1) {
      const minDist = 0.14;
      for (let iter = 0; iter < 12; iter++) {
        for (let i = 0; i < arr.length; i++) {
          for (let j = i + 1; j < arr.length; j++) {
            let dx = arr[j].x - arr[i].x;
            let dy = arr[j].y - arr[i].y;
            let d = Math.hypot(dx, dy);
            if (d < minDist) {
              if (d < 1e-4) {
                const a = ((i * 7 + j * 13) % 12) * (Math.PI / 6);
                dx = Math.cos(a) * 0.01;
                dy = Math.sin(a) * 0.01;
                d = 0.01;
              }
              const push = (minDist - d) * 0.5;
              const ux = (dx / d) * push;
              const uy = (dy / d) * push;
              arr[i].x -= ux; arr[i].y -= uy;
              arr[j].x += ux; arr[j].y += uy;
            }
          }
        }
      }
    }
    const pos = new Map();
    for (let i = 0; i < arr.length; i++) {
      // Point label away from nearest neighbor cluster
      let nx = 0, ny = 0, wsum = 0;
      for (let j = 0; j < arr.length; j++) {
        if (i === j) continue;
        const dx = arr[j].x - arr[i].x;
        const dy = arr[j].y - arr[i].y;
        const d = Math.hypot(dx, dy);
        if (d < 0.65 && d > 1e-4) {
          const w = 1 / (d * d);
          nx += (dx / d) * w;
          ny += (dy / d) * w;
          wsum += w;
        }
      }
      let textpos = "top center";
      if (wsum > 0) {
        const angle = Math.atan2(-ny, -nx);
        const deg = ((angle * 180) / Math.PI + 360) % 360;
        if (deg >= 337.5 || deg < 22.5) textpos = "middle right";
        else if (deg >= 22.5 && deg < 67.5) textpos = "top right";
        else if (deg >= 67.5 && deg < 112.5) textpos = "top center";
        else if (deg >= 112.5 && deg < 157.5) textpos = "top left";
        else if (deg >= 157.5 && deg < 202.5) textpos = "middle left";
        else if (deg >= 202.5 && deg < 247.5) textpos = "bottom left";
        else if (deg >= 247.5 && deg < 292.5) textpos = "bottom center";
        else textpos = "bottom right";
      }
      pos.set(arr[i].id, { x: arr[i].x, y: arr[i].y, textpos });
    }
    return pos;
  }

  function spread3D(points, spread) {
    const arr = points.map((p) => ({ id: p.id, x: p.x, y: p.y, z: p.z }));
    if (spread && arr.length > 1) {
      const minDist = 0.14;
      for (let iter = 0; iter < 10; iter++) {
        for (let i = 0; i < arr.length; i++) {
          for (let j = i + 1; j < arr.length; j++) {
            let dx = arr[j].x - arr[i].x;
            let dy = arr[j].y - arr[i].y;
            let dz = arr[j].z - arr[i].z;
            let d = Math.hypot(dx, dy, dz);
            if (d < minDist) {
              if (d < 1e-4) { dx = 0.01; dy = 0.01; dz = 0.01; d = 0.0173; }
              const push = (minDist - d) * 0.5;
              const ux = (dx / d) * push, uy = (dy / d) * push, uz = (dz / d) * push;
              arr[i].x -= ux; arr[i].y -= uy; arr[i].z -= uz;
              arr[j].x += ux; arr[j].y += uy; arr[j].z += uz;
            }
          }
        }
      }
    }
    const pos = new Map();
    for (const p of arr) pos.set(p.id, { x: p.x, y: p.y, z: p.z });
    return pos;
  }

  function axis2D(meta) {
    return {
      title: { text: meta.title, font: { size: 12, color: "#cbd5e1" }, standoff: 10 },
      range: [-2.6, 2.6],
      tickvals: [-2, -1, 0, 1, 2],
      ticktext: [`−2 ${meta.low}`, "−1", "0", "+1", `+2 ${meta.high}`],
      tickfont: { size: 11, color: "#94a3b8" },
      gridcolor: "rgba(51, 65, 85, 0.42)",
      gridwidth: 1,
      zeroline: true,
      zerolinecolor: "rgba(148, 163, 184, 0.55)",
      zerolinewidth: 1.5,
      fixedrange: true,
    };
  }

  function axis3D(meta) {
    return {
      title: { text: meta.title, font: { size: 11, color: "#cbd5e1" } },
      range: [-2.35, 2.35],
      tickvals: [-2, -1, 0, 1, 2],
      ticktext: [`−2 ${meta.low}`, "−1", "0", "+1", `+2 ${meta.high}`],
      tickfont: { size: 10, color: "#94a3b8" },
      gridcolor: "rgba(51, 65, 85, 0.5)",
      zerolinecolor: "rgba(148, 163, 184, 0.45)",
      zerolinewidth: 2,
      showbackground: true,
      backgroundcolor: "rgba(11, 18, 32, 0.52)",
      showspikes: false,
    };
  }

  // Crisp 3D coordinate crosshairs through (0,0,0) — far clearer than opaque intersecting planes.
  function zeroCrosshairs3D() {
    const lo = -2.35, hi = 2.35;
    const line = (x, y, z) => ({
      type: "scatter3d",
      mode: "lines",
      x, y, z,
      line: { color: "rgba(148, 163, 184, 0.45)", width: 2.5 },
      hoverinfo: "skip",
      showlegend: false,
    });
    return [
      line([lo, hi], [0, 0], [0, 0]),
      line([0, 0], [lo, hi], [0, 0]),
      line([0, 0], [0, 0], [lo, hi]),
    ];
  }

  function render2D(el, points, opts, cfg) {
    const positions = spread2D(points, cfg.xKey, cfg.yKey, opts.jitter);
    const ids = [];
    const xs = [], ys = [], labels = [], textpos = [], colors = [], sizes = [], hover = [], lineColors = [], lineWidths = [];

    for (const p of points) {
      const pt = positions.get(p.id);
      const isSel = opts.selected === p.id;
      ids.push(p.id);
      xs.push(pt.x);
      ys.push(pt.y);
      labels.push(esc(shortName(p.name)));
      textpos.push(pt.textpos);
      colors.push(COLORS[p.conf] || COLORS.ohne);
      sizes.push(isSel ? 14 : 10);
      hover.push(`<b>${esc(p.name)}</b><br>${p.hover}`);
      lineColors.push(isSel ? "#f8fafc" : "rgba(7, 12, 22, 0.85)");
      lineWidths.push(isSel ? 2.5 : 1.3);
    }

    const data = [];
    if (opts.selected) {
      const sel = points.find((p) => p.id === opts.selected);
      if (sel) {
        const pt = positions.get(sel.id);
        data.push({
          type: "scatter",
          mode: "markers",
          x: [pt.x],
          y: [pt.y],
          hoverinfo: "skip",
          showlegend: false,
          marker: {
            size: 26,
            color: "rgba(227, 179, 65, 0.16)",
            line: { color: "#e3b341", width: 2 },
          },
        });
      }
    }

    data.push({
      type: "scatter",
      mode: opts.labels ? "markers+text" : "markers",
      name: "Gäste",
      x: xs,
      y: ys,
      text: labels,
      textposition: textpos,
      textfont: {
        size: 9.8,
        color: "#cbd5e1",
        family: "ui-sans-serif, system-ui, -apple-system, sans-serif",
      },
      customdata: hover,
      hovertemplate: "%{customdata}<extra></extra>",
      marker: {
        size: sizes,
        color: colors,
        line: { color: lineColors, width: lineWidths },
      },
      cliponaxis: false,
    });

    const annotations = cfg.quadrants.map((q) => ({
      x: q.x,
      y: q.y,
      xref: "x",
      yref: "y",
      text: q.text,
      showarrow: false,
      xanchor: q.align,
      yanchor: q.y > 0 ? "top" : "bottom",
      font: { size: 10.5, color: "rgba(148, 163, 184, 0.58)" },
    }));

    if (points.length === 0) {
      annotations.push({
        text: "Keine Gäste mit diesen Filtern auf dieser Projektion",
        x: 0.5, y: 0.5, xref: "paper", yref: "paper",
        showarrow: false,
        font: { color: "#94a3b8", size: 14 },
      });
    }

    const lay = {
      paper_bgcolor: "rgba(0,0,0,0)",
      plot_bgcolor: "rgba(9, 15, 27, 0.55)",
      margin: { l: 56, r: 24, t: 18, b: 48 },
      showlegend: false,
      hovermode: "closest",
      hoverlabel: {
        bgcolor: "#0b1220",
        bordercolor: "#334155",
        font: { color: "#e2e8f0", size: 12 },
      },
      xaxis: axis2D(cfg.xAxis),
      yaxis: axis2D(cfg.yAxis),
      annotations,
    };

    const config = {
      responsive: true,
      displaylogo: false,
      displayModeBar: false,
    };

    el.__rzIds = ids;
    const modeChanged = el.__rzMode !== opts.mode;
    el.__rzMode = opts.mode;

    if (!el.__rzInitialized || modeChanged) {
      Plotly.newPlot(el, data, lay, config);
      bindEvents(el);
    } else {
      Plotly.react(el, data, lay, config);
    }
  }

  function render3D(el, points, opts) {
    const positions = spread3D(points, opts.jitter);
    const ids = [];
    const xs = [], ys = [], zs = [], labels = [], colors = [], sizes = [], hover = [], lineColors = [];

    for (const p of points) {
      const pt = positions.get(p.id);
      const isSel = opts.selected === p.id;
      ids.push(p.id);
      xs.push(pt.x);
      ys.push(pt.y);
      zs.push(pt.z);
      labels.push(esc(shortName(p.name)));
      colors.push(COLORS[p.conf] || COLORS.ohne);
      sizes.push(isSel ? 11 : 8);
      hover.push(`<b>${esc(p.name)}</b><br>${p.hover}`);
      lineColors.push(isSel ? "#f8fafc" : "rgba(5, 10, 20, 0.7)");
    }

    const data = zeroCrosshairs3D();
    data.push({
      type: "scatter3d",
      mode: opts.labels ? "markers+text" : "markers",
      name: "Gäste",
      x: xs, y: ys, z: zs,
      text: labels,
      textposition: "top center",
      textfont: { size: 10, color: "#cbd5e1" },
      customdata: hover,
      hovertemplate: "%{customdata}<extra></extra>",
      marker: {
        size: sizes,
        color: colors,
        line: { color: lineColors, width: 1.5 },
      },
    });

    if (opts.selected) {
      const sel = points.find((p) => p.id === opts.selected);
      if (sel) {
        const pt = positions.get(sel.id);
        data.push({
          type: "scatter3d",
          mode: "markers",
          hoverinfo: "skip",
          x: [pt.x], y: [pt.y], z: [pt.z],
          marker: {
            size: 18,
            color: "rgba(227, 179, 65, 0.14)",
            symbol: "circle",
            line: { color: "#e3b341", width: 3 },
          },
          showlegend: false,
        });
      }
    }

    const camera = el.__rzCamera || {
      eye: { x: 1.6, y: 1.5, z: 1.05 },
      up: { x: 0, y: 0, z: 1 },
      center: { x: 0, y: 0, z: 0 },
    };

    const lay = {
      paper_bgcolor: "rgba(0,0,0,0)",
      margin: { l: 0, r: 0, t: 6, b: 0 },
      showlegend: false,
      hoverlabel: {
        bgcolor: "#0b1220",
        bordercolor: "#334155",
        font: { color: "#e2e8f0", size: 12 },
      },
      scene: {
        xaxis: axis3D(AXIS_META.lr),
        yaxis: axis3D(AXIS_META.la),
        zaxis: axis3D(AXIS_META.ki),
        camera,
        aspectmode: "cube",
        dragmode: "orbit",
        bgcolor: "rgba(0,0,0,0)",
      },
    };

    if (points.length === 0) {
      lay.annotations = [{
        text: "Keine Gäste mit allen drei Achsen in dieser Auswahl",
        x: 0.5, y: 0.5, xref: "paper", yref: "paper",
        showarrow: false,
        font: { color: "#94a3b8", size: 14 },
      }];
    }

    const config = {
      responsive: true,
      displaylogo: false,
      modeBarButtonsToRemove: ["sendDataToCloud", "hoverClosest3d"],
    };

    el.__rzIds = ids;
    const modeChanged = el.__rzMode !== opts.mode;
    el.__rzMode = opts.mode;

    if (!el.__rzInitialized || modeChanged) {
      el.__rzCamera = camera;
      Plotly.newPlot(el, data, lay, config);
      bindEvents(el);
    } else {
      Plotly.react(el, data, lay, config);
    }
  }

  function bindEvents(el) {
    el.__rzInitialized = true;
    el.removeAllListeners && el.removeAllListeners("plotly_click");
    el.removeAllListeners && el.removeAllListeners("plotly_relayout");
    el.on("plotly_relayout", (ev) => {
      if (ev && ev["scene.camera"]) el.__rzCamera = ev["scene.camera"];
    });
    el.on("plotly_click", (ev) => {
      if (!ev.points || !ev.points.length) return;
      const pt = ev.points[0];
      if (!pt.data || pt.data.name !== "Gäste") return;
      const id = (el.__rzIds || [])[pt.pointNumber];
      if (id && window.rzOnSelect) window.rzOnSelect(id);
    });
  }

  window.rzCloudRender = function (pointsJson, optsJson) {
    const el = document.getElementById("cloud");
    if (!el || !window.Plotly) return;
    const points = JSON.parse(pointsJson);
    const opts = JSON.parse(optsJson);
    const mode = opts.mode || "lr_la";
    if (mode === "3d") {
      render3D(el, points, opts);
    } else {
      render2D(el, points, opts, MODE_2D[mode] || MODE_2D.lr_la);
    }
  };
})();
