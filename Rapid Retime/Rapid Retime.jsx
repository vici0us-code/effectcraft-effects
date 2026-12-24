// Rapid Retime.jsx: speed ramping and time-remapping workflow panel for EffectCraft.
// Apply speed percentages, reverse clips, freeze frames, and enable time remapping.

(function (thisObj) {
  var ui = thisObj instanceof Panel ? thisObj : new Window("palette", "Rapid Retime", undefined, { resizeable: true });
  ui.orientation = "column";
  ui.alignChildren = ["fill", "top"];
  ui.spacing = 8;
  ui.margins = 12;

  ui.add("statictext", undefined, "Fast speed control and time remapping for selected layers.", { name: "info" });

  function setStatus(txt) { status.text = txt; }
  function msg(e) { return e && e.message ? e.message : String(e); }

  var speedGroup = ui.add("panel", undefined, "Speed");
  speedGroup.orientation = "column";
  speedGroup.alignChildren = ["fill", "top"];
  speedGroup.margins = 10;

  var pctRow = speedGroup.add("group");
  pctRow.add("statictext", undefined, "Speed %");
  var pctEdit = pctRow.add("edittext", undefined, "200", { name: "percent" });
  pctEdit.characters = 6;

  var applyBtn = speedGroup.add("button", undefined, "Apply Speed", { name: "apply" });
  var slowBtn = speedGroup.add("button", undefined, "Half Speed (50%)", { name: "half" });
  var fastBtn = speedGroup.add("button", undefined, "Double Speed (200%)", { name: "double" });
  var reverseBtn = speedGroup.add("button", undefined, "Reverse", { name: "reverse" });

  var remapGroup = ui.add("panel", undefined, "Time Remapping");
  remapGroup.orientation = "column";
  remapGroup.alignChildren = ["fill", "top"];
  remapGroup.margins = 10;

  var remapBtn = remapGroup.add("button", undefined, "Enable Time Remapping", { name: "remap" });
  var freezeBtn = remapGroup.add("button", undefined, "Freeze Frame", { name: "freeze" });

  var status = ui.add("statictext", undefined, "Select one or more layers, then apply a speed.", { name: "status" });
  status.alignment = ["fill", "top"];

  function stretch(pct) {
    if (!(pct > 0)) { setStatus("Speed percent must be positive."); return; }
    try {
      app.run("layer.timeStretch", { percent: pct });
      setStatus("Speed set to " + pct + "%.");
    } catch (e) { setStatus("Speed failed: " + msg(e)); }
  }

  applyBtn.onClick = function () {
    var pct = parseFloat(pctEdit.text);
    if (!(pct > 0)) { setStatus("Speed percent must be positive."); return; }
    stretch(pct);
  };
  slowBtn.onClick = function () { pctEdit.text = "50"; stretch(50); };
  fastBtn.onClick = function () { pctEdit.text = "200"; stretch(200); };
  reverseBtn.onClick = function () {
    try { app.run("layer.timeReverse", {}); setStatus("Reversed selected layers."); }
    catch (e) { setStatus("Reverse failed: " + msg(e)); }
  };
  remapBtn.onClick = function () {
    try { app.run("layer.enableTimeRemap", {}); setStatus("Time remapping enabled."); }
    catch (e) { setStatus("Time remap failed: " + msg(e)); }
  };
  freezeBtn.onClick = function () {
    try { app.run("layer.freezeFrame", {}); setStatus("Froze selected layers."); }
    catch (e) { setStatus("Freeze failed: " + msg(e)); }
  };

  if (ui instanceof Window) ui.show(); else ui.layout.layout(true);
})(this);
