// Quick Export.jsx: a fast encode/export panel for EffectCraft, as a dockable
// ScriptUI panel. Queues the active comp with the chosen codec settings
// (format, quality, bitrate, ProRes profile, output path) and optionally
// starts rendering.

(function (thisObj) {
  var ui = thisObj instanceof Panel ? thisObj : new Window("palette", "Quick Export", undefined, { resizeable: true });
  ui.orientation = "column";
  ui.alignChildren = ["fill", "top"];
  ui.spacing = 8;
  ui.margins = 12;

  ui.add("statictext", undefined, "Encode the active comp with tuned codec settings.", { name: "info" });

  var fmtGroup = ui.add("panel", undefined, "Codec");
  fmtGroup.orientation = "column";
  fmtGroup.alignChildren = ["fill", "top"];
  fmtGroup.margins = 10;

  var fmtRow = fmtGroup.add("group");
  fmtRow.add("statictext", undefined, "Format");
  var format = fmtRow.add("dropdownlist", undefined, ["H.264", "ProRes", "PNG Sequence", "GIF"], { name: "format" });
  format.selection = 0;

  var profRow = fmtGroup.add("group");
  profRow.add("statictext", undefined, "ProRes Profile");
  var profile = profRow.add("dropdownlist", undefined, ["proxy", "lt", "standard", "hq", "4444", "4444xq"], { name: "profile" });
  profile.selection = 3;

  var qRow = fmtGroup.add("group");
  qRow.add("statictext", undefined, "Quality (1-100)");
  var quality = qRow.add("edittext", undefined, "85", { name: "quality" });
  quality.characters = 5;

  var bRow = fmtGroup.add("group");
  bRow.add("statictext", undefined, "Bitrate kbps");
  var bitrate = bRow.add("edittext", undefined, "20000", { name: "bitrate" });
  bitrate.characters = 7;

  var outRow = fmtGroup.add("group");
  outRow.add("statictext", undefined, "Output path");
  var outPath = outRow.add("edittext", undefined, "", { name: "output" });
  outPath.characters = 24;

  var buttons = ui.add("group");
  buttons.alignment = ["fill", "top"];
  var addBtn = buttons.add("button", undefined, "Add to Queue", { name: "add" });
  var renderBtn = buttons.add("button", undefined, "Render Now", { name: "render" });

  var status = ui.add("statictext", undefined, "Open a comp, tune the settings, then queue it.", { name: "status" });
  status.alignment = ["fill", "top"];

  function setStatus(text) { status.text = text; }

  function fmtName() { return format.selection ? String(format.selection) : "H.264"; }

  function fmtCode(name) {
    if (name === "ProRes") return "prores";
    if (name === "PNG Sequence") return "png";
    if (name === "GIF") return "gif";
    return "h264";
  }

  function defaultExt(name) {
    if (name === "ProRes") return ".mov";
    if (name === "PNG Sequence") return "_[#####].png";
    if (name === "GIF") return ".gif";
    return ".mp4";
  }

  // Append the right extension when the user left it off.
  function withExt(path, name) {
    if (!path) return path;
    if (name === "PNG Sequence") return path.indexOf("[") >= 0 ? path : path + defaultExt(name);
    var base = path.replace(/[\\/]+$/, "");
    var leaf = base.split(/[\\/]/).pop();
    return leaf.indexOf(".") >= 0 ? path : path + defaultExt(name);
  }

  function activeComp() {
    var proj = app.project;
    var comp = proj ? proj.activeItem : null;
    return (comp && comp instanceof CompItem) ? comp : null;
  }

  // Output-module extras the ScriptUI-facing API does not wrap (quality,
  // bitrate, profile) go through EffectCraft's script command directly. `idx`
  // is the 1-based render-queue index of the item just added.
  function applyEncodeSettings(idx, name) {
    var params = { index: idx, module: 1 };
    var q = Math.max(1, Math.min(100, parseFloat(quality.text) || 85));
    var b = Math.max(50, Math.min(500000, parseFloat(bitrate.text) || 20000));
    if (name === "H.264") {
      params.quality = q;
      params.bitrate = b;
    } else if (name === "ProRes") {
      params.proresProfile = profile.selection ? String(profile.selection) : "standard";
    }
    try { __call("renderQueue.setOutputModule", params); } catch (e) { /* settings are best-effort */ }
  }

  function samePath(a, b) {
    if (!a || !b) return false;
    var norm = function (s) { return String(s).replace(/\\/g, "/").toLowerCase(); };
    return norm(a) === norm(b);
  }

  function queueComp(startRender) {
    var comp = activeComp();
    if (!comp) { setStatus("Open a composition first."); return; }
    var name = fmtName();
    try {
      var path = withExt(outPath.text.replace(/^\s+|\s+$/g, ""), name);
      // Rendering replaces a queued item that writes to the same file:
      // EffectCraft refuses to let one render write a file twice.
      if (startRender && path) {
        var rq = app.project.renderQueue;
        for (var i = rq.numItems; i >= 1; i--) {
          var f = rq.item(i).outputModule(1).file;
          if (f && samePath(f.fsName, path)) rq.item(i).remove();
        }
      }
      var item = app.project.renderQueue.items.add(comp);
      var idx = app.project.renderQueue.numItems;
      var om = item.outputModule(1);
      // applyTemplate errors when the module is already on that format; the
      // queue item is still usable, so keep going either way.
      try { om.applyTemplate(name); } catch (t) { /* already this format */ }
      applyEncodeSettings(idx, name);
      if (path) om.file = path;
      var n = app.project.renderQueue.numItems;
      if (startRender) {
        setStatus("Rendering " + comp.name + " as " + name + "…");
        app.project.renderQueue.render();
        setStatus("Rendered " + comp.name + " as " + name + (path ? " → " + path : "") + ".");
      } else {
        setStatus("Queued " + comp.name + " as " + name + " (queue: " + n + ")" + (path ? " → " + path : "") + ".");
      }
    } catch (e) {
      setStatus("Failed: " + e.toString());
    }
  }

  addBtn.onClick = function () { queueComp(false); };
  renderBtn.onClick = function () { queueComp(true); };

  if (ui instanceof Window) ui.show();
  else ui.layout.layout(true);
})(this);
