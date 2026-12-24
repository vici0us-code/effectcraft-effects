// Motion Utilities Pro.jsx: advanced time and keyframe tools for EffectCraft.
// Time stretch, reverse, time remapping, freeze frames and keyframe shifting.

(function (thisObj) {
  var ui = thisObj instanceof Panel ? thisObj : new Window("palette", "Motion Utilities Pro", undefined, { resizeable: true });
  ui.orientation = "column";
  ui.alignChildren = ["fill", "top"];
  ui.spacing = 8;
  ui.margins = 12;

  ui.add("statictext", undefined, "Pro time remapping and keyframe positioning tools.", { name: "info" });

  function setStatus(txt) { status.text = txt; }
  function msg(e) { return e && e.message ? e.message : String(e); }

  var timeGroup = ui.add("panel", undefined, "Layer Time");
  timeGroup.orientation = "column";
  timeGroup.alignChildren = ["fill", "top"];
  timeGroup.margins = 10;

  var pctRow = timeGroup.add("group");
  pctRow.add("statictext", undefined, "Stretch %");
  var pctEdit = pctRow.add("edittext", undefined, "100", { name: "percent" });
  pctEdit.characters = 6;
  var stretchBtn = timeGroup.add("button", undefined, "Apply Time Stretch", { name: "stretch" });
  var reverseBtn = timeGroup.add("button", undefined, "Reverse Layer", { name: "reverse" });
  var remapBtn = timeGroup.add("button", undefined, "Enable Time Remapping", { name: "remap" });
  var freezeBtn = timeGroup.add("button", undefined, "Freeze Frame", { name: "freeze" });
  var freezeLastBtn = timeGroup.add("button", undefined, "Freeze on Last Frame", { name: "freezeLast" });

  var keyGroup = ui.add("panel", undefined, "Keyframe Tools");
  keyGroup.orientation = "column";
  keyGroup.alignChildren = ["fill", "top"];
  keyGroup.margins = 10;

  var deltaRow = keyGroup.add("group");
  deltaRow.add("statictext", undefined, "Move (s)");
  var deltaEdit = deltaRow.add("edittext", undefined, "0.1", { name: "delta" });
  deltaEdit.characters = 6;
  var moveBtn = keyGroup.add("button", undefined, "Move Selected Keyframes", { name: "moveKeys" });
  var easeBtn = keyGroup.add("button", undefined, "Easy Ease Selected", { name: "ease" });

  var status = ui.add("statictext", undefined, "Select layers or keyframes, then apply a tool.", { name: "status" });
  status.alignment = ["fill", "top"];

  function run(cmd, params, ok, fail) {
    try { app.run(cmd, params || {}); setStatus(ok); }
    catch (e) { setStatus(fail + ": " + msg(e)); }
  }

  stretchBtn.onClick = function () {
    var pct = parseFloat(pctEdit.text);
    if (!(pct > 0)) { setStatus("Stretch percent must be positive."); return; }
    run("layer.timeStretch", { percent: pct }, "Time stretched to " + pct + "%.", "Time stretch failed");
  };
  reverseBtn.onClick = function () { run("layer.timeReverse", {}, "Reversed selected layers.", "Reverse failed"); };
  remapBtn.onClick = function () { run("layer.enableTimeRemap", {}, "Enabled time remapping.", "Time remap failed"); };
  freezeBtn.onClick = function () { run("layer.freezeFrame", {}, "Froze selected layers.", "Freeze failed"); };
  freezeLastBtn.onClick = function () { run("layer.freezeOnLastFrame", {}, "Froze selected layers on last frame.", "Freeze last failed"); };

  moveBtn.onClick = function () {
    var delta = parseFloat(deltaEdit.text);
    if (isNaN(delta)) { setStatus("Delta must be a number of seconds."); return; }
    run("keys.move", { delta: delta }, "Moved selected keyframes by " + delta + "s.", "Move keys failed");
  };
  easeBtn.onClick = function () { run("keys.easyEase", { which: "both" }, "Applied Easy Ease.", "Easy Ease failed"); };

  if (ui instanceof Window) ui.show(); else ui.layout.layout(true);
})(this);
