// Animation Expression Presets.jsx: animation expression presets for EffectCraft, as a dockable
// ScriptUI panel. Applies wiggle, loop and smooth expressions to the selected
// properties, or clears them.

(function (thisObj) {
  var ui = thisObj instanceof Panel ? thisObj : new Window("palette", "Animation Expression Presets", undefined, { resizeable: true });
  ui.orientation = "column";
  ui.alignChildren = ["fill", "top"];
  ui.spacing = 8;
  ui.margins = 12;

  ui.add("statictext", undefined, "Expression presets for the selected properties.", { name: "info" });

  var preset = ui.add("dropdownlist", undefined, ["Wiggle", "Loop Out (Cycle)", "Loop Out (Ping Pong)", "Loop In (Cycle)", "Random Hold", "Smooth"], { name: "preset" });
  preset.selection = 0;

  var wiggleGroup = ui.add("panel", undefined, "Wiggle");
  wiggleGroup.orientation = "column";
  wiggleGroup.alignChildren = ["fill", "top"];
  wiggleGroup.margins = 10;
  var freqRow = wiggleGroup.add("group");
  freqRow.add("statictext", undefined, "Frequency");
  var freq = freqRow.add("edittext", undefined, "2", { name: "freq" });
  freq.characters = 5;
  var ampRow = wiggleGroup.add("group");
  ampRow.add("statictext", undefined, "Amplitude");
  var amp = ampRow.add("edittext", undefined, "30", { name: "amp" });
  amp.characters = 5;

  var buttons = ui.add("group");
  buttons.alignment = ["fill", "top"];
  var applyBtn = buttons.add("button", undefined, "Apply", { name: "apply" });
  var clearBtn = buttons.add("button", undefined, "Clear", { name: "clear" });

  var status = ui.add("statictext", undefined, "Select properties in the timeline, then Apply.", { name: "status" });
  status.alignment = ["fill", "top"];

  function setStatus(text) { status.text = text; }

  function selectedProperties() {
    var proj = app.project;
    var comp = proj ? proj.activeItem : null;
    if (!comp || !(comp instanceof CompItem)) return [];
    return comp.selectedProperties;
  }

  function expressionFor() {
    var name = preset.selection ? String(preset.selection) : "Wiggle";
    var f = parseFloat(freq.text) || 2;
    var a = parseFloat(amp.text) || 30;
    switch (name) {
      case "Loop Out (Cycle)": return "loopOut('cycle')";
      case "Loop Out (Ping Pong)": return "loopOut('pingpong')";
      case "Loop In (Cycle)": return "loopIn('cycle')";
      case "Random Hold": return "var f = Math.floor(time * 10); seedRandom(f, true); value * (0.8 + random(100) / 250);";
      case "Smooth": return "smooth(0.2, 5)";
      default: return "wiggle(" + f + ", " + a + ")";
    }
  }

  applyBtn.onClick = function () {
    var props = selectedProperties();
    if (!props.length) { setStatus("Select at least one property in the timeline first."); return; }
    var code = expressionFor(), count = 0, i;
    for (i = 0; i < props.length; i++) {
      try {
        var p = props[i];
        p.expressionEnabled = true;
        p.expression = code;
        count++;
      } catch (e) { /* properties that can't hold expressions are skipped */ }
    }
    setStatus(count + " expression(s) applied: " + code);
  };

  clearBtn.onClick = function () {
    var props = selectedProperties();
    if (!props.length) { setStatus("Select at least one property in the timeline first."); return; }
    var count = 0, i;
    for (i = 0; i < props.length; i++) {
      try {
        if (props[i].expressionEnabled) {
          props[i].expression = "";
          props[i].expressionEnabled = false;
          count++;
        }
      } catch (e) { /* ignore */ }
    }
    setStatus(count + " expression(s) cleared.");
  };

  if (ui instanceof Window) ui.show();
  else ui.layout.layout(true);
})(this);
