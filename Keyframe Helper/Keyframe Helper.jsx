// Keyframe Helper.jsx: keyframe and layer utility panel for EffectCraft.
// Easy Ease, add keyframes, freeze frames, and reveal animated properties.

(function (thisObj) {
  var ui = thisObj instanceof Panel ? thisObj : new Window("palette", "Keyframe Helper", undefined, { resizeable: true });
  ui.orientation = "column";
  ui.alignChildren = ["fill", "top"];
  ui.spacing = 8;
  ui.margins = 12;

  ui.add("statictext", undefined, "Keyframe and layer utilities for fast editing.", { name: "info" });

  function getComp() {
    var proj = app.project;
    var comp = proj ? proj.activeItem : null;
    if (!comp || !(comp instanceof CompItem)) return null;
    return comp;
  }
  function setStatus(txt) { status.text = txt; }
  function msg(e) { return e && e.message ? e.message : String(e); }

  var keyGroup = ui.add("panel", undefined, "Keyframes");
  keyGroup.orientation = "column";
  keyGroup.alignChildren = ["fill", "top"];
  keyGroup.margins = 10;

  var easeRow = keyGroup.add("group");
  easeRow.add("statictext", undefined, "Ease");
  var easeList = easeRow.add("dropdownlist", undefined, ["Both", "In", "Out"], { name: "easeWhich" });
  easeList.selection = 0;
  var easeBtn = keyGroup.add("button", undefined, "Easy Ease", { name: "easyEase" });
  var addKeyBtn = keyGroup.add("button", undefined, "Add Keyframe at CTI", { name: "addKey" });
  var revealBtn = keyGroup.add("button", undefined, "Reveal Keyframes", { name: "revealKeys" });

  var timeGroup = ui.add("panel", undefined, "Layer Time");
  timeGroup.orientation = "column";
  timeGroup.alignChildren = ["fill", "top"];
  timeGroup.margins = 10;

  var freezeBtn = timeGroup.add("button", undefined, "Freeze Frame", { name: "freezeFrame" });
  var freezeLastBtn = timeGroup.add("button", undefined, "Freeze on Last Frame", { name: "freezeLast" });

  var status = ui.add("statictext", undefined, "Select layers or properties, then use a tool.", { name: "status" });
  status.alignment = ["fill", "top"];

  easeBtn.onClick = function () {
    var which = easeList.selection ? String(easeList.selection).toLowerCase() : "both";
    if (which === "in") which = "in";
    else if (which === "out") which = "out";
    else which = "both";
    try { app.run("keys.easyEase", { which: which }); setStatus("Applied Easy Ease (" + which + ")."); }
    catch (e) { setStatus("Easy Ease failed: " + msg(e)); }
  };

  addKeyBtn.onClick = function () {
    try { app.run("anim.addKeyframe", {}); setStatus("Added keyframe at CTI."); }
    catch (e) { setStatus("Add keyframe failed: " + msg(e)); }
  };

  revealBtn.onClick = function () {
    if (!getComp()) { setStatus("Open a composition first."); return; }
    try { app.run("anim.reveal", { kind: "keyframes" }); setStatus("Revealed keyframes."); }
    catch (e) { setStatus("Reveal failed: " + msg(e)); }
  };

  freezeBtn.onClick = function () {
    try { app.run("layer.freezeFrame", {}); setStatus("Froze selected layers."); }
    catch (e) { setStatus("Freeze failed: " + msg(e)); }
  };

  freezeLastBtn.onClick = function () {
    try { app.run("layer.freezeOnLastFrame", {}); setStatus("Froze selected layers on last frame."); }
    catch (e) { setStatus("Freeze last failed: " + msg(e)); }
  };

  if (ui instanceof Window) ui.show(); else ui.layout.layout(true);
})(this);
