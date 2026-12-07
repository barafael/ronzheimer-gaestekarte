// The 3D point cloud, drawn by Plotly (vendored). Rust calls window.rzCloudRender with JSON; a click
// on a point calls window.rzOnSelect(id), installed by the Leptos app.
(function () {
  const COLORS = { hoch: "#34d399", mittel: "#fbbf24", niedrig: "#93c5fd", ohne: "#f87171" };

  function hash(s) {
    let h = 2166136261;
    for (let i = 0; i < s.length; i++) {
      h ^= s.charCodeAt(i);
      h = Math.imul(h, 16777619);
    }
    return (h >>> 0) % 2001 / 1000 - 1;
  }

  function esc(s) {
    return String(s).replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" }[c]));
  }

  function rgba(hex, alpha) {
    const n = parseInt(hex.slice(1), 16);
    return `rgba(${(n >> 16) & 255},${(n >> 8) & 255},${n & 255},${alpha})`;
  }

  function axis(title, low, high) {
    return {
      title: { text: title, font: { size: 12, color: "#cbd5e1" } },
      range: [-2.3, 2.3],
      tickvals: [-2, -1, 0, 1, 2],
      ticktext: [low + " −2", "−1", "0", "+1", "+2 " + high],
      tickfont: { size: 10, color: "#94a3b8" },
      gridcolor: "#263650",
      zerolinecolor: "#7c8db5",
      zerolinewidth: 2.5,
      showbackground: true,
      backgroundcolor: "rgba(17,26,43,0.55)",
      showspikes: false,
    };
  }

  function layout(camera, empty) {
    const l = {
      paper_bgcolor: "rgba(0,0,0,0)",
      margin: { l: 0, r: 0, t: 8, b: 0 },
      showlegend: false,
      hoverlabel: {
        bgcolor: "#0b1220",
        bordercolor: "#334155",
        font: { color: "#e2e8f0", size: 12 },
      },
      scene: {
        xaxis: axis("Links ↔ Rechts", "links", "rechts"),
        yaxis: axis("Liberal ↔ Autoritär", "liberal", "autoritär"),
        zaxis: axis("Kollektivistisch ↔ Individualistisch", "kollektiv", "individualistisch"),
        camera: camera,
        aspectmode: "cube",
        dragmode: "orbit",
        bgcolor: "rgba(0,0,0,0)",
      },
    };
    if (empty) {
      l.annotations = [{
        text: "Keine Gäste mit diesen Filtern",
        x: 0.5, y: 0.5, xref: "paper", yref: "paper",
        showarrow: false, font: { color: "#94a3b8", size: 14 },
      }];
    }
    return l;
  }

  // The three coordinate planes at x, y or z = 0. They are deliberately faint so the points stay
  // readable, but they make the octants visible from every camera angle.
  function zeroPlanes() {
    const lo = -2.3, hi = 2.3;
    const plane = (name, arg) => ({
      type: "surface",
      name: name,
      x: arg.x, y: arg.y, z: arg.z,
      surfacecolor: [[0, 0], [0, 0]],
      colorscale: [[0, "rgba(148,163,184,0.9)"], [1, "rgba(148,163,184,0.9)"]],
      cmin: 0, cmax: 1,
      showscale: false,
      opacity: 0.12,
      lighting: { ambient: 1, diffuse: 0, specular: 0 },
      hoverinfo: "skip",
      showlegend: false,
    });
    return [
      plane("x = 0", { x: [[0, 0], [0, 0]], y: [[lo, hi], [lo, hi]], z: [[lo, lo], [hi, hi]] }),
      plane("y = 0", { x: [[lo, hi], [lo, hi]], y: [[0, 0], [0, 0]], z: [[lo, lo], [hi, hi]] }),
      plane("z = 0", { x: [[lo, hi], [lo, hi]], y: [[lo, lo], [hi, hi]], z: [[0, 0], [0, 0]] }),
    ];
  }

  window.rzCloudRender = function (pointsJson, optsJson) {
    const el = document.getElementById("cloud");
    if (!el || !window.Plotly) return;
    const points = JSON.parse(pointsJson);
    const opts = JSON.parse(optsJson);
    const ids = [];
    const xs = [], ys = [], zs = [], texts = [], colors = [], symbols = [], sizes = [], hover = [], lineColors = [];

    for (const p of points) {
      ids.push(p.id);
      const j = opts.jitter ? 0.13 : 0;
      xs.push(p.x + (j ? hash(p.id + "x") * j : 0));
      ys.push(p.y + (j ? hash(p.id + "y") * j : 0));
      zs.push(p.z + (j ? hash(p.id + "z") * j : 0));
      texts.push(esc(p.name));
      const c = COLORS[p.conf] || COLORS.ohne;
      colors.push(p.complete ? c : rgba(c, 0.5));
      symbols.push(p.complete ? "circle" : "circle-open");
      sizes.push(p.complete ? 8 : 7);
      hover.push(p.hover);
      lineColors.push(p.complete ? "rgba(5,10,20,0.55)" : "rgba(248,113,113,0.9)");
    }

    const trace = {
      type: "scatter3d",
      mode: "markers",
      x: xs, y: ys, z: zs,
      text: texts,
      customdata: hover,
      hovertemplate: "<b>%{text}</b><br>%{customdata}<extra></extra>",
      marker: {
        size: sizes,
        color: colors,
        symbol: symbols,
        line: { color: lineColors, width: 1 },
      },
      name: "Gäste",
    };

    const data = zeroPlanes();
    data.push(trace);
    const sel = opts.selected && points.find((p) => p.id === opts.selected);
    if (sel) {
      const j = opts.jitter ? 0.13 : 0;
      data.push({
        type: "scatter3d", mode: "markers", hoverinfo: "skip",
        x: [sel.x + (j ? hash(sel.id + "x") * j : 0)],
        y: [sel.y + (j ? hash(sel.id + "y") * j : 0)],
        z: [sel.z + (j ? hash(sel.id + "z") * j : 0)],
        marker: { size: 18, color: "rgba(0,0,0,0)", symbol: "circle",
                  line: { color: "#f8fafc", width: 3 } },
        showlegend: false,
      });
    }

    el.__rzIds = ids;
    const config = {
      responsive: true,
      displaylogo: false,
      modeBarButtonsToRemove: ["sendDataToCloud"],
      scene: { dragmode: "orbit" },
    };

    if (!el.__rzInitialized) {
      el.__rzCamera = { eye: { x: 1.65, y: 1.5, z: 1.05 }, up: { x: 0, y: 0, z: 1 }, center: { x: 0, y: 0, z: 0 } };
      Plotly.newPlot(el, data, layout(el.__rzCamera, points.length === 0), config);
      el.__rzInitialized = true;
      el.on("plotly_relayout", (ev) => {
        if (ev && ev["scene.camera"]) el.__rzCamera = ev["scene.camera"];
      });
      el.on("plotly_click", (ev) => {
        if (!ev.points || !ev.points.length) return;
        const pt = ev.points[0];
        if (!pt.data || pt.data.name !== "Gäste") return;
        const i = pt.pointNumber;
        const id = (el.__rzIds || [])[i];
        if (id && window.rzOnSelect) window.rzOnSelect(id);
      });
    } else {
      Plotly.react(el, data, layout(el.__rzCamera, points.length === 0), config);
    }
  };
})();
