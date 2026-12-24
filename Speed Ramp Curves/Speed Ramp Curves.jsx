// Speed Ramp Curves.jsx: speed ramps for EffectCraft, as a dockable ScriptUI panel.
//
// Enables time remapping on the selected layers and writes an eased speed ramp
// (start speed -> end speed) as one key per frame on the Time Remap property.
// Negative speeds play the source backwards; 0 holds.

(function (thisObj) {
  var ui = thisObj instanceof Panel ? thisObj : new Window("palette", "Speed Ramp Curves", undefined, { resizeable: true });
  ui.orientation = "column";
  ui.alignChildren = ["fill", "top"];
  ui.spacing = 8;
  ui.margins = 12;

  ui.add("statictext", undefined, "Speed ramps on the selected layers.", { name: "info" });

  var speedGroup = ui.add("panel", undefined, "Ramp");
  speedGroup.orientation = "column";
  speedGroup.alignChildren = ["fill", "top"];
  speedGroup.margins = 10;
  var startRow = speedGroup.add("group");
  startRow.add("statictext", undefined, "Start speed %");
  var startSpeed = startRow.add("edittext", undefined, "100", { name: "start" });
  startSpeed.characters = 6;
  var endRow = speedGroup.add("group");
  endRow.add("statictext", undefined, "End speed %");
  var endSpeed = endRow.add("edittext", undefined, "100", { name: "end" });
  endSpeed.characters = 6;
  var easeRow = speedGroup.add("group");
  easeRow.add("statictext", undefined, "Ease");
  var ease = easeRow.add("dropdownlist", undefined, ["Linear", "Ease In-Out"], { name: "ease" });
  ease.selection = 1;

  var buttons = ui.add("group");
  buttons.alignment = ["fill", "top"];
  var applyBtn = buttons.add("button", undefined, "Apply Ramp", { name: "apply" });
  var clearBtn = buttons.add("button", undefined, "Clear Remap", { name: "clear" });

  var status = ui.add("statictext", undefined, "Select layers first. Negative speed plays backwards.", { name: "status" });
  status.alignment = ["fill", "top"];

  function setStatus(text) { status.text = text; }

  function selectedLayers() {
    var proj = app.project;
    var comp = proj ? proj.activeItem : null;
    if (!comp || !(comp instanceof CompItem)) return [];
    return comp.selectedLayers;
  }

  applyBtn.onClick = function () {
    var layers = selectedLayers();
    if (!layers.length) { setStatus("Select at least one layer first."); return; }
    var s0 = (parseFloat(startSpeed.text) || 0) / 100;
    var s1 = (parseFloat(endSpeed.text) || 0) / 100;
    var smooth = ease.selection && String(ease.selection) === "Ease In-Out";
    var applied = 0, i;
    for (i = 0; i < layers.length; i++) {
      var layer = layers[i];
      if (!layer.source) continue;
      try {
        layer.timeRemapEnabled = true;
        var remap = layer.property("Time Remap");
        while (remap.numKeys > 0) remap.removeKey(remap.numKeys);
        var fps = layer.containingComp.frameRate || 24;
        var t0 = layer.inPoint, t1 = layer.outPoint;
        if (!(t1 > t0)) continue;
        var dur = layer.source.duration;
        var src = Math.max(0, Math.min(dur, layer.inPoint - layer.startTime));
        var n = Math.max(1, Math.ceil((t1 - t0) * fps));
        var last = t0;
        for (var k = 0; k <= n; k++) {
          var t = Math.min(t1 - 1e-4, t0 + k / fps);
          var u = (t - t0) / (t1 - t0);
          var w = smooth ? u * u * (3 - 2 * u) : u;
          remap.setValueAtTime(t, Math.max(0, Math.min(dur, src)));
          last = t;
          src += (1 / fps) * (s0 + (s1 - s0) * w);
        }
        applied++;
      } catch (e) { /* layers that can't be remapped are skipped */ }
    }
    setStatus(applied + " layer(s) remapped from " + Math.round(s0 * 100) + "% to " + Math.round(s1 * 100) + "% speed.");
  };

  clearBtn.onClick = function () {
    var layers = selectedLayers();
    if (!layers.length) { setStatus("Select at least one layer first."); return; }
    var cleared = 0, i;
    for (i = 0; i < layers.length; i++) {
      try {
        if (layers[i].timeRemapEnabled) {
          layers[i].timeRemapEnabled = false;
          cleared++;
        }
      } catch (e) { /* ignore */ }
    }
    setStatus(cleared + " layer(s) cleared.");
  };

  if (ui instanceof Window) ui.show();
  else ui.layout.layout(true);
})(this);
