// Motion Utilities Classic.jsx: classic keyframe and easing helpers for EffectCraft.
// Easy Ease variants, hold toggles, keyframe addition and mute/unmute.

(function (thisObj) {
  var ui = thisObj instanceof Panel ? thisObj : new Window("palette", "Motion Utilities Classic", undefined, { resizeable: true });
  ui.orientation = "column";
  ui.alignChildren = ["fill", "top"];
  ui.spacing = 8;
  ui.margins = 12;

  ui.add("statictext", undefined, "Classic keyframe easing and animation helpers.", { name: "info" });

  function setStatus(txt) { status.text = txt; }
  function msg(e) { return e && e.message ? e.message : String(e); }

  var easeGroup = ui.add("panel", undefined, "Easing");
  easeGroup.orientation = "column";
  easeGroup.alignChildren = ["fill", "top"];
  easeGroup.margins = 10;

  var bothBtn = easeGroup.add("button", undefined, "Easy Ease", { name: "easeBoth" });
  var inBtn = easeGroup.add("button", undefined, "Easy Ease In", { name: "easeIn" });
  var outBtn = easeGroup.add("button", undefined, "Easy Ease Out", { name: "easeOut" });

  var keyGroup = ui.add("panel", undefined, "Keyframes");
  keyGroup.orientation = "column";
  keyGroup.alignChildren = ["fill", "top"];
  keyGroup.margins = 10;

  var addBtn = keyGroup.add("button", undefined, "Add Keyframe at CTI", { name: "addKey" });
  var holdBtn = keyGroup.add("button", undefined, "Toggle Hold Keyframe", { name: "hold" });
  var muteBtn = keyGroup.add("button", undefined, "Mute Keyframes", { name: "mute" });
  var unmuteBtn = keyGroup.add("button", undefined, "Unmute Keyframes", { name: "unmute" });

  var status = ui.add("statictext", undefined, "Select keyframes or properties, then use a tool.", { name: "status" });
  status.alignment = ["fill", "top"];

  function run(cmd, params, ok, fail) {
    try { app.run(cmd, params || {}); setStatus(ok); }
    catch (e) { setStatus(fail + ": " + msg(e)); }
  }

  bothBtn.onClick = function () { run("keys.easyEase", { which: "both" }, "Easy Ease applied.", "Easy Ease failed"); };
  inBtn.onClick = function () { run("keys.easyEase", { which: "in" }, "Easy Ease In applied.", "Easy Ease In failed"); };
  outBtn.onClick = function () { run("keys.easyEase", { which: "out" }, "Easy Ease Out applied.", "Easy Ease Out failed"); };
  addBtn.onClick = function () { run("anim.addKeyframe", {}, "Keyframe added at CTI.", "Add keyframe failed"); };
  holdBtn.onClick = function () { run("keys.toggleHold", {}, "Toggled hold keyframe.", "Toggle hold failed"); };
  muteBtn.onClick = function () { run("keys.setMuted", { muted: true }, "Muted keyframes.", "Mute failed"); };
  unmuteBtn.onClick = function () { run("keys.setMuted", { muted: false }, "Unmuted keyframes.", "Unmute failed"); };

  if (ui instanceof Window) ui.show(); else ui.layout.layout(true);
})(this);
