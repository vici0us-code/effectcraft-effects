// Expand Precomps.jsx: workflow panel for EffectCraft.
// Expands selected pre-composition layers back into the current composition.

(function (thisObj) {
  var ui = thisObj instanceof Panel ? thisObj : new Window("palette", "Expand Precomps", undefined, { resizeable: true });
  ui.orientation = "column";
  ui.alignChildren = ["fill", "top"];
  ui.spacing = 8;
  ui.margins = 12;

  ui.add("statictext", undefined, "Expand selected pre-compositions into their layers.", { name: "info" });

  function getComp() {
    var proj = app.project;
    var comp = proj ? proj.activeItem : null;
    if (!comp || !(comp instanceof CompItem)) return null;
    return comp;
  }
  function setStatus(txt) { status.text = txt; }
  function msg(e) { return e && e.message ? e.message : String(e); }

  var optsGroup = ui.add("panel", undefined, "Options");
  optsGroup.orientation = "column";
  optsGroup.alignChildren = ["fill", "top"];
  optsGroup.margins = 10;

  var forceCheck = optsGroup.add("checkbox", undefined, "Force (unpack even if the picture changes)", { name: "force" });
  forceCheck.value = false;

  var previewBtn = ui.add("button", undefined, "Preview (Dry Run)", { name: "preview" });
  var applyBtn = ui.add("button", undefined, "Expand Precomps", { name: "apply" });

  var status = ui.add("statictext", undefined, "Select one or more pre-composition layers.", { name: "status" });
  status.alignment = ["fill", "top"];

  function selectedLayers() {
    var comp = getComp();
    if (!comp) return null;
    var layers = comp.selectedLayers;
    if (!layers || !layers.length) return null;
    return layers;
  }

  function runUnpre(force, dryRun) {
    var layers = selectedLayers();
    if (!layers) { setStatus("Select one or more pre-composition layers first."); return; }
    var ids = [];
    for (var i = 0; i < layers.length; i++) ids.push(layers[i].__id);
    var params = { layers: ids };
    if (force) params.force = true;
    if (dryRun) params.dryRun = true;
    try {
      var r = app.run("layer.unprecompose", params);
      var warnings = r && r.warnings ? r.warnings : [];
      if (dryRun) {
        setStatus(warnings.length ? ("Dry run warnings: " + warnings.join("; ")) : "Dry run: no warnings.");
      } else {
        setStatus("Expanded " + (r && r.layers !== undefined ? r.layers : "selected") + " layer(s)." +
          (warnings.length ? " Warnings: " + warnings.join("; ") : ""));
      }
    } catch (e) { setStatus("Expand Precomps failed: " + msg(e)); }
  }

  previewBtn.onClick = function () { runUnpre(!!forceCheck.value, true); };
  applyBtn.onClick = function () { runUnpre(!!forceCheck.value, false); };

  if (ui instanceof Window) ui.show(); else ui.layout.layout(true);
})(this);
