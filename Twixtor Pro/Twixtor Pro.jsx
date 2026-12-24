// Twixtor Pro.jsx: retiming for EffectCraft, as a dockable ScriptUI panel.
// Speed-ramps the selected layers by stretching them, and turns on motion-based
// frame blending (Pixel Motion) plus motion blur for smooth slow motion.
// In the spirit of the AE plugin of the same name.

(function (thisObj) {
  var ui = thisObj instanceof Panel ? thisObj : new Window("palette", "Twixtor Pro", undefined, { resizeable: true });
  ui.orientation = "column";
  ui.alignChildren = ["fill", "top"];
  ui.spacing = 8;
  ui.margins = 12;

  ui.add("statictext", undefined, "Retime the selected layers: speed + smooth blending.", { name: "info" });

  var speedGroup = ui.add("panel", undefined, "Retime");
  speedGroup.orientation = "column";
  speedGroup.alignChildren = ["fill", "top"];
  speedGroup.margins = 10;

  var speedRow = speedGroup.add("group");
  speedRow.add("statictext", undefined, "Speed %");
  var speed = speedRow.add("edittext", undefined, "50", { name: "speed" });
  speed.characters = 6;
  speedRow.add("statictext", undefined, "(100 = normal)");

  var methodRow = speedGroup.add("group");
  methodRow.add("statictext", undefined, "Blending");
  var method = methodRow.add("dropdownlist", undefined, ["Pixel Motion", "Frame Mix", "Off"], { name: "method" });
  method.selection = 0;

  var blurGroup = ui.add("panel", undefined, "Smoothing");
  blurGroup.orientation = "column";
  blurGroup.alignChildren = ["fill", "top"];
  blurGroup.margins = 10;
  var blurCheck = blurGroup.add("checkbox", undefined, "Motion blur (best for slow motion)", { name: "blur" });
  blurCheck.value = true;

  var buttons = ui.add("group");
  buttons.alignment = ["fill", "top"];
  var applyBtn = buttons.add("button", undefined, "Apply", { name: "apply" });
  var resetBtn = buttons.add("button", undefined, "Reset", { name: "reset" });

  var status = ui.add("statictext", undefined, "Select layers, set the speed, then Apply.", { name: "status" });
  status.alignment = ["fill", "top"];

  function setStatus(text) { status.text = text; }

  function selectedLayers() {
    var proj = app.project;
    var comp = proj ? proj.activeItem : null;
    if (!comp || !(comp instanceof CompItem)) return null;
    return { comp: comp, layers: comp.selectedLayers };
  }

  function blendingFor() {
    var name = method.selection ? String(method.selection) : "Pixel Motion";
    if (name === "Frame Mix") return FrameBlendingType.FRAME_MIX;
    if (name === "Off") return FrameBlendingType.NO_FRAME_BLEND;
    return FrameBlendingType.PIXEL_MOTION;
  }

  applyBtn.onClick = function () {
    var sel = selectedLayers();
    if (!sel || !sel.layers.length) { setStatus("Select at least one layer first."); return; }
    var pct = parseFloat(speed.text);
    if (!(pct > 0)) { setStatus("Speed must be a positive number."); return; }
    // Stretch is a duration multiplier: 50% speed = 200% stretch.
    var stretch = 10000 / pct;
    var mode = blendingFor();
    var blur = !!blurCheck.value;
    var count = 0, i;
    for (i = 0; i < sel.layers.length; i++) {
      var layer = sel.layers[i];
      try {
        layer.stretch = stretch;
        layer.frameBlendingType = mode;
        layer.motionBlur = blur;
        count++;
      } catch (e) { /* layers that can't be retimed are skipped */ }
    }
    // The comp-level switch must be on for layer frame blending to show.
    if (mode !== FrameBlendingType.NO_FRAME_BLEND) {
      try { sel.comp.frameBlending = true; } catch (e) { /* ignore */ }
    }
    if (blur) {
      try { sel.comp.motionBlur = true; } catch (e) { /* ignore */ }
    }
    setStatus(count + " layer(s) retimed to " + pct + "% speed" +
      (mode !== FrameBlendingType.NO_FRAME_BLEND ? " with " + String(method.selection) : "") +
      (blur ? " + motion blur" : "") + ".");
  };

  resetBtn.onClick = function () {
    var sel = selectedLayers();
    if (!sel || !sel.layers.length) { setStatus("Select at least one layer first."); return; }
    var count = 0, i;
    for (i = 0; i < sel.layers.length; i++) {
      try {
        var layer = sel.layers[i];
        layer.stretch = 100;
        layer.frameBlendingType = FrameBlendingType.NO_FRAME_BLEND;
        layer.motionBlur = false;
        count++;
      } catch (e) { /* ignore */ }
    }
    setStatus(count + " layer(s) reset to 100% speed.");
  };

  if (ui instanceof Window) ui.show();
  else ui.layout.layout(true);
})(this);
