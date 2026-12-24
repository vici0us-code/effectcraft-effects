// RSMB Pro.jsx: motion blur control for EffectCraft, as a dockable ScriptUI
// panel. Sets the comp's shutter angle / phase and sample counts, and switches
// motion blur on for the comp and the selected layers. In the spirit of the AE
// plugin of the same name.

(function (thisObj) {
  var ui = thisObj instanceof Panel ? thisObj : new Window("palette", "RSMB Pro", undefined, { resizeable: true });
  ui.orientation = "column";
  ui.alignChildren = ["fill", "top"];
  ui.spacing = 8;
  ui.margins = 12;

  ui.add("statictext", undefined, "Tune motion blur for the active comp.", { name: "info" });

  var blurGroup = ui.add("panel", undefined, "Shutter");
  blurGroup.orientation = "column";
  blurGroup.alignChildren = ["fill", "top"];
  blurGroup.margins = 10;

  var angleRow = blurGroup.add("group");
  angleRow.add("statictext", undefined, "Shutter Angle");
  var angle = angleRow.add("edittext", undefined, "180", { name: "angle" });
  angle.characters = 5;
  angleRow.add("statictext", undefined, "deg (180 = film look)");

  var phaseRow = blurGroup.add("group");
  phaseRow.add("statictext", undefined, "Shutter Phase");
  var phase = phaseRow.add("edittext", undefined, "0", { name: "phase" });
  phase.characters = 5;
  phaseRow.add("statictext", undefined, "deg");

  var sampleRow = blurGroup.add("group");
  sampleRow.add("statictext", undefined, "Samples / frame");
  var samples = sampleRow.add("edittext", undefined, "16", { name: "samples" });
  samples.characters = 5;
  sampleRow.add("statictext", undefined, "(4-64)");

  var layerCheck = blurGroup.add("checkbox", undefined, "Also enable blur on selected layers", { name: "layers" });
  layerCheck.value = true;

  var buttons = ui.add("group");
  buttons.alignment = ["fill", "top"];
  var applyBtn = buttons.add("button", undefined, "Apply", { name: "apply" });
  var offBtn = buttons.add("button", undefined, "Motion Blur Off", { name: "off" });

  var status = ui.add("statictext", undefined, "Apply writes the shutter settings to the comp.", { name: "status" });
  status.alignment = ["fill", "top"];

  function setStatus(text) { status.text = text; }

  function activeComp() {
    var proj = app.project;
    var comp = proj ? proj.activeItem : null;
    return (comp && comp instanceof CompItem) ? comp : null;
  }

  applyBtn.onClick = function () {
    var comp = activeComp();
    if (!comp) { setStatus("Open a composition first."); return; }
    var a = parseFloat(angle.text);
    var ph = parseFloat(phase.text);
    var s = Math.round(parseFloat(samples.text) || 16);
    if (!(a >= 0 && a <= 720)) { setStatus("Shutter angle must be between 0 and 720."); return; }
    if (!(ph >= -720 && ph <= 720)) { setStatus("Shutter phase must be between -720 and 720."); return; }
    s = Math.max(4, Math.min(64, s));
    try {
      comp.shutterAngle = a;
      comp.shutterPhase = ph;
      comp.motionBlurSamplesPerFrame = s;
      comp.motionBlur = true;
      var count = 0, i;
      if (layerCheck.value) {
        var layers = comp.selectedLayers;
        for (i = 0; i < layers.length; i++) {
          try { layers[i].motionBlur = true; count++; } catch (e) { /* ignore */ }
        }
      }
      setStatus("Motion blur on: shutter " + a + "°, phase " + ph + "°, " + s + " samples" +
        (layerCheck.value ? ", " + count + " layer(s) enabled" : "") + ".");
    } catch (e) {
      setStatus("Failed: " + e.toString());
    }
  };

  offBtn.onClick = function () {
    var comp = activeComp();
    if (!comp) { setStatus("Open a composition first."); return; }
    try {
      comp.motionBlur = false;
      var layers = comp.selectedLayers, count = 0, i;
      for (i = 0; i < layers.length; i++) {
        try { layers[i].motionBlur = false; count++; } catch (e) { /* ignore */ }
      }
      setStatus("Motion blur off (comp and " + count + " layer(s)).");
    } catch (e) {
      setStatus("Failed: " + e.toString());
    }
  };

  if (ui instanceof Window) ui.show();
  else ui.layout.layout(true);
})(this);
