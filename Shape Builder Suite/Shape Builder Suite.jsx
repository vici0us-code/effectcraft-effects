// Shape Builder Suite.jsx: workflow panel for EffectCraft, providing shape‑layer utilities.
// Implements creating basic shapes, applying simple modifiers, and exporting shape data.

(function (thisObj) {
  var ui = thisObj instanceof Panel ? thisObj : new Window("palette", "Shape Builder Suite", undefined, { resizeable: true });
  ui.orientation = "column";
  ui.alignChildren = ["fill", "top"];
  ui.spacing = 8;
  ui.margins = 12;

  ui.add("statictext", undefined, "Shape‑layer creation and simple modifiers.", { name: "info" });

  // Helper to get active comp
  function getComp() {
    var proj = app.project;
    var comp = proj ? proj.activeItem : null;
    if (!comp || !(comp instanceof CompItem)) return null;
    return comp;
  }

  function setStatus(txt) { status.text = txt; }
  function msg(e) { return e && e.message ? e.message : String(e); }

  // Shape creation group
  var shapeGroup = ui.add("panel", undefined, "Create Shape");
  shapeGroup.orientation = "column";
  shapeGroup.alignChildren = ["fill", "top"];
  shapeGroup.margins = 10;

  var shapeRow = shapeGroup.add("group");
  shapeRow.add("statictext", undefined, "Shape");
  var shapeList = shapeRow.add("dropdownlist", undefined, ["Rectangle", "Ellipse", "Star", "Polygon"], { name: "shape" });
  shapeList.selection = 0;

  var sizeRow = shapeGroup.add("group");
  sizeRow.add("statictext", undefined, "Size (px)");
  var sizeEdit = sizeRow.add("edittext", undefined, "200", { name: "size" });
  sizeEdit.characters = 6;

  var createBtn = shapeGroup.add("button", undefined, "Create Shape", { name: "create" });

  // Modifier group
  var modGroup = ui.add("panel", undefined, "Modifiers");
  modGroup.orientation = "column";
  modGroup.alignChildren = ["fill", "top"];
  modGroup.margins = 10;

  var roundRow = modGroup.add("group");
  roundRow.add("statictext", undefined, "Roundness %");
  var roundEdit = roundRow.add("edittext", undefined, "0", { name: "round" });
  roundEdit.characters = 4;

  var applyModBtn = modGroup.add("button", undefined, "Apply to Selected", { name: "applyMod" });

  // Export group
  var exportGroup = ui.add("panel", undefined, "Export Shape Data");
  exportGroup.orientation = "column";
  exportGroup.alignChildren = ["fill", "top"];
  exportGroup.margins = 10;

  var pathRow = exportGroup.add("group");
  pathRow.add("statictext", undefined, "Path (.json)");
  var pathEdit = pathRow.add("edittext", undefined, "C:\\Temp\\shape.json", { name: "path" });
  pathEdit.characters = 30;

  var exportBtn = exportGroup.add("button", undefined, "Export", { name: "export" });

  var status = ui.add("statictext", undefined, "Ready.", { name: "status" });
  status.alignment = ["fill", "top"];

  // Handlers
  createBtn.onClick = function () {
    var comp = getComp();
    if (!comp) { setStatus("Select a composition first."); return; }
    var shape = shapeList.selection ? String(shapeList.selection) : "Rectangle";
    var size = parseFloat(sizeEdit.text);
    if (!(size > 0)) { setStatus("Size must be positive."); return; }
    try {
      var layer = comp.layers.addShape();
      layer.name = shape + " Shape";
      var grp = layer.property("ADBE Root Vectors Group").addProperty("ADBE Vector Group");
      var shapeProp;
      if (shape === "Rectangle") shapeProp = grp.property("ADBE Vectors Group").addProperty("ADBE Vector Shape - Rect");
      else if (shape === "Ellipse") shapeProp = grp.property("ADBE Vectors Group").addProperty("ADBE Vector Shape - Ellipse");
      else if (shape === "Star") shapeProp = grp.property("ADBE Vectors Group").addProperty("ADBE Vector Shape - Star");
      else shapeProp = grp.property("ADBE Vectors Group").addProperty("ADBE Vector Shape - Polygon");
      shapeProp.property("ADBE Vector Shape Size").setValue([size, size]);
      setStatus(shape + " created.");
    } catch (e) { setStatus("Create failed: " + msg(e)); }
  };

  applyModBtn.onClick = function () {
    var comp = getComp();
    if (!comp) { setStatus("Select a composition first."); return; }
    var round = parseFloat(roundEdit.text);
    if (isNaN(round)) { setStatus("Roundness must be a number."); return; }
    var sel = comp.selectedLayers;
    if (!sel || !sel.length) { setStatus("Select a shape layer."); return; }
    try {
      for (var i = 0; i < sel.length; i++) {
        var layer = sel[i];
        var grp = layer.property("ADBE Root Vectors Group").property(1);
        var shapeProp = grp.property("ADBE Vectors Group").property(1);
        shapeProp.property("ADBE Vector Roundness").setValue(round);
      }
      setStatus("Roundness set to " + round + "%.");
    } catch (e) { setStatus("Modifier failed: " + msg(e)); }
  };

  exportBtn.onClick = function () {
    var comp = getComp();
    if (!comp) { setStatus("Select a composition first."); return; }
    var sel = comp.selectedLayers;
    if (!sel || !sel.length) { setStatus("Select a shape layer to export."); return; }
    var path = pathEdit.text;
    var data = [];
    for (var i = 0; i < sel.length; i++) {
      var layer = sel[i];
      var grp = layer.property("ADBE Root Vectors Group").property(1);
      var shapeProp = grp.property("ADBE Vectors Group").property(1);
      data.push({
        name: layer.name,
        type: shapeProp.matchName,
        size: shapeProp.property("ADBE Vector Shape Size").value,
        roundness: shapeProp.property("ADBE Vector Roundness").value
      });
    }
    try { app.project.save(); } catch (e) {}
    try {
      var f = new File(path);
      f.open("w");
      f.write(JSON.stringify(data, null, 2));
      f.close();
      setStatus("Exported to " + path);
    } catch (e) { setStatus("Export failed: " + msg(e)); }
  };

  if (ui instanceof Window) ui.show(); else ui.layout.layout(true);
})(this);
