// Mocha Pro.jsx: planar tracking and roto-mask tracking for EffectCraft, as a
// dockable ScriptUI panel. In the spirit of the AE plugin of the same name:
// tracks a plane with a Perspective/Parallel Corner Pin or Transform tracker,
// applies the track (Corner Pin, Transform or Stabilize), and tracks a roto
// mask across the shot with EffectCraft's mask tracker.

(function (thisObj) {
  var ui = thisObj instanceof Panel ? thisObj : new Window("palette", "Mocha Pro", undefined, { resizeable: true });
  ui.orientation = "column";
  ui.alignChildren = ["fill", "top"];
  ui.spacing = 8;
  ui.margins = 12;

  ui.add("statictext", undefined, "Planar tracking, roto masks and match moves.", { name: "info" });

  var trackGroup = ui.add("panel", undefined, "Planar Track");
  trackGroup.orientation = "column";
  trackGroup.alignChildren = ["fill", "top"];
  trackGroup.margins = 10;

  var typeRow = trackGroup.add("group");
  typeRow.add("statictext", undefined, "Type");
  var trackType = typeRow.add("dropdownlist", undefined, [
    "Perspective Corner Pin", "Parallel Corner Pin", "Transform", "Stabilize"
  ], { name: "trackType" });
  trackType.selection = 0;

  var targetRow = trackGroup.add("group");
  targetRow.add("statictext", undefined, "Apply to");
  var target = targetRow.add("dropdownlist", undefined, [
    "Layer Above", "Tracked Layer"
  ], { name: "target" });
  target.selection = 0;

  var trackBtn = trackGroup.add("button", undefined, "Track & Apply", { name: "track" });

  var maskGroup = ui.add("panel", undefined, "Roto Mask");
  maskGroup.orientation = "column";
  maskGroup.alignChildren = ["fill", "top"];
  maskGroup.margins = 10;

  var methodRow = maskGroup.add("group");
  methodRow.add("statictext", undefined, "Method");
  var maskMethod = methodRow.add("dropdownlist", undefined, [
    "Position", "Position & Scale", "Position, Scale & Rotation", "Perspective", "Position, Scale, Rotation & Skew"
  ], { name: "maskMethod" });
  maskMethod.selection = 2;

  var dirRow = maskGroup.add("group");
  dirRow.add("statictext", undefined, "Direction");
  var maskDir = dirRow.add("dropdownlist", undefined, ["Forward", "Backward"], { name: "maskDir" });
  maskDir.selection = 0;

  var maskBtn = maskGroup.add("button", undefined, "Track Mask", { name: "mask" });

  var status = ui.add("statictext", undefined, "Select a layer to track. Draw a mask on it for roto.", { name: "status" });
  status.alignment = ["fill", "top"];

  function setStatus(text) { status.text = text; }

  function chosen(list) {
    return list.selection ? String(list.selection) : "";
  }

  function message(e) {
    return e && e.message ? e.message : String(e);
  }

  function selectedLayer() {
    var proj = app.project;
    var comp = proj ? proj.activeItem : null;
    if (!comp || !(comp instanceof CompItem)) return null;
    var layers = comp.selectedLayers;
    if (!layers || !layers.length) return null;
    return { comp: comp, layer: layers[0] };
  }

  // Poll the trackers so results of a blocking track are written into the
  // project (track.status runs the same poll the UI does every frame).
  function pollTrack() {
    try { return app.run("track.status", {}); } catch (e) { return null; }
  }

  // The layer's mask group ("Masks" / ADBE Mask Parade), or null.
  function findMasks(layer) {
    var names = ["ADBE Mask Parade", "Masks"];
    for (var i = 0; i < names.length; i++) {
      try {
        var g = layer.property(names[i]);
        if (g && g.numProperties > 0) return g;
      } catch (e) { /* try the next name */ }
    }
    return null;
  }

  function trackHandler() {
    var sel = selectedLayer();
    if (!sel) { setStatus("Select a layer to track first."); return; }
    var typeName = chosen(trackType);
    var kind = "perspective";
    if (typeName === "Parallel Corner Pin") kind = "affine";
    else if (typeName === "Transform") kind = "transform";
    else if (typeName === "Stabilize") kind = "stabilize";

    var params = { kind: kind };
    if (kind === "transform") {
      params.position = true;
      params.rotation = true;
      params.scale = true;
    }
    var toTracked = chosen(target) === "Tracked Layer";
    if (toTracked) params.target = sel.layer.__id;

    try {
      var created = app.run("track.new", params);
      app.run("track.analyze", { tracker: created.tracker, direction: "forward", wait: true });
      pollTrack();
      var applied = app.run("track.apply", { tracker: created.tracker });
      var where = kind === "stabilize" ? "the tracked layer" : (toTracked ? "the tracked layer" : "the layer above");
      setStatus(created.name + " (" + typeName + ") applied to " + where + ": " + applied.frames + " frames.");
    } catch (e) {
      setStatus("Track failed: " + message(e));
    }
  }

  var METHOD_IDS = {
    "Position": "position",
    "Position & Scale": "positionScale",
    "Position, Scale & Rotation": "positionScaleRotation",
    "Perspective": "perspective",
    "Position, Scale, Rotation & Skew": "positionScaleRotationSkew"
  };

  function maskHandler() {
    var sel = selectedLayer();
    if (!sel) { setStatus("Select a layer with a mask first."); return; }
    var methodName = chosen(maskMethod);
    var method = METHOD_IDS[methodName] || "positionScaleRotation";
    var dir = chosen(maskDir) === "Backward" ? "backward" : "forward";
    var params = { method: method, direction: dir, wait: true };
    var masks = findMasks(sel.layer);
    if (masks && masks.numProperties === 1) params.mask = 1;
    try {
      var r = app.run("track.mask", params);
      // A blocking track leaves its frames queued for the next poll, which
      // writes the Mask Path keys; track.status runs that poll.
      var st = pollTrack();
      if (st && st.mask && st.mask.error) {
        setStatus("Mask tracking stopped: " + st.mask.error);
        return;
      }
      setStatus("Mask tracked " + dir + " (" + methodName + "): " + r.frames + " frames.");
    } catch (e) {
      setStatus("Mask track failed: " + message(e));
    }
  }

  trackBtn.onClick = trackHandler;
  maskBtn.onClick = maskHandler;

  if (ui instanceof Window) ui.show();
  else ui.layout.layout(true);
})(this);
