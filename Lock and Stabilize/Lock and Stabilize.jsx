// Lock and Stabilize.jsx: stabilization and layer-locking workflow panel for EffectCraft.
// Locks/unlocks layers, stabilizes with Warp Stabilizer, and tracks + stabilizes the selected layer.

(function (thisObj) {
  var ui = thisObj instanceof Panel ? thisObj : new Window("palette", "Lock and Stabilize", undefined, { resizeable: true });
  ui.orientation = "column";
  ui.alignChildren = ["fill", "top"];
  ui.spacing = 8;
  ui.margins = 12;

  ui.add("statictext", undefined, "Lock layers and stabilize shots.", { name: "info" });

  function getComp() {
    var proj = app.project;
    var comp = proj ? proj.activeItem : null;
    if (!comp || !(comp instanceof CompItem)) return null;
    return comp;
  }
  function selectedLayer() {
    var comp = getComp();
    if (!comp) return null;
    var layers = comp.selectedLayers;
    if (!layers || !layers.length) return null;
    return layers[0];
  }
  function setStatus(txt) { status.text = txt; }
  function msg(e) { return e && e.message ? e.message : String(e); }

  var lockGroup = ui.add("panel", undefined, "Layer Locks");
  lockGroup.orientation = "column";
  lockGroup.alignChildren = ["fill", "top"];
  lockGroup.margins = 10;

  var lockBtn = lockGroup.add("button", undefined, "Lock Selected Layers", { name: "lock" });
  var unlockBtn = lockGroup.add("button", undefined, "Unlock All Layers", { name: "unlock" });

  var stabGroup = ui.add("panel", undefined, "Stabilization");
  stabGroup.orientation = "column";
  stabGroup.alignChildren = ["fill", "top"];
  stabGroup.margins = 10;

  var warpBtn = stabGroup.add("button", undefined, "Warp Stabilizer", { name: "warp" });
  var trackBtn = stabGroup.add("button", undefined, "Track & Stabilize", { name: "track" });

  var status = ui.add("statictext", undefined, "Select a layer, then lock or stabilize.", { name: "status" });
  status.alignment = ["fill", "top"];

  lockBtn.onClick = function () {
    var comp = getComp();
    if (!comp) { setStatus("Open a composition first."); return; }
    var layers = comp.selectedLayers;
    if (!layers || !layers.length) { setStatus("Select one or more layers first."); return; }
    try {
      app.run("layer.setSwitch", { switch: "lock", value: true });
      setStatus("Locked " + layers.length + " layer(s).");
    } catch (e) { setStatus("Lock failed: " + msg(e)); }
  };

  unlockBtn.onClick = function () {
    if (!getComp()) { setStatus("Open a composition first."); return; }
    try { app.run("layer.unlockAll", {}); setStatus("Unlocked all layers."); }
    catch (e) { setStatus("Unlock failed: " + msg(e)); }
  };

  warpBtn.onClick = function () {
    if (!getComp()) { setStatus("Open a composition first."); return; }
    try {
      app.run("track.warpStabilizer", { wait: true });
      setStatus("Warp Stabilizer applied to selected layer(s).");
    } catch (e) { setStatus("Warp stabilize failed: " + msg(e)); }
  };

  trackBtn.onClick = function () {
    var layer = selectedLayer();
    if (!layer) { setStatus("Select a layer to track first."); return; }
    try {
      var created = app.run("track.new", { kind: "stabilize" });
      app.run("track.analyze", { tracker: created.tracker, direction: "forward", wait: true });
      var applied = app.run("track.apply", { tracker: created.tracker });
      setStatus(created.name + " stabilized: " + applied.frames + " frames.");
    } catch (e) { setStatus("Track & stabilize failed: " + msg(e)); }
  };

  if (ui instanceof Window) ui.show(); else ui.layout.layout(true);
})(this);
