// Production Utility Suite.jsx: workflow panel for EffectCraft, providing composition utilities.
// Implements scaling, cropping, markers, work area, and frame export via EffectCraft engine commands.

(function (thisObj) {
  var ui = thisObj instanceof Panel ? thisObj : new Window("palette", "Production Utility Suite", undefined, { resizeable: true });
  ui.orientation = "column";
  ui.alignChildren = ["fill", "top"];
  ui.spacing = 8;
  ui.margins = 12;

  ui.add("statictext", undefined, "Composition utilities: scale, crop, work area, markers, export.", { name: "info" });

  // Helper to get the active comp.
  function getComp() {
    var proj = app.project;
    var comp = proj ? proj.activeItem : null;
    if (!comp || !(comp instanceof CompItem)) return null;
    return comp;
  }

  function setStatus(text) { status.text = text; }
  function message(e) { return e && e.message ? e.message : String(e); }

  // ---------------- Composition Group ----------------
  var compGroup = ui.add("panel", undefined, "Composition");
  compGroup.orientation = "column";
  compGroup.alignChildren = ["fill", "top"];
  compGroup.margins = 10;

  // Scale row
  var scaleRow = compGroup.add("group");
  scaleRow.add("statictext", undefined, "Scale factor");
  var scaleEdit = scaleRow.add("edittext", undefined, "2", { name: "scale" });
  scaleEdit.characters = 6;

  var scaleBtn = compGroup.add("button", undefined, "Scale Comp", { name: "scaleBtn" });

  // Crop buttons
  var cropLayerBtn = compGroup.add("button", undefined, "Crop to Layer Bounds", { name: "cropLayer" });
  var cropRoiBtn = compGroup.add("button", undefined, "Crop to ROI", { name: "cropRoi" });

  // Work area rows
  var waRow = compGroup.add("group");
  waRow.add("statictext", undefined, "Work Area start");
  var waStart = waRow.add("edittext", undefined, "0", { name: "waStart" });
  waStart.characters = 8;
  waRow.add("statictext", undefined, "end");
  var waEnd = waRow.add("edittext", undefined, "", { name: "waEnd" });
  waEnd.characters = 8;
  var setWaBtn = compGroup.add("button", undefined, "Set Work Area", { name: "setWa" });
  var trimWaBtn = compGroup.add("button", undefined, "Trim to Work Area", { name: "trimWa" });

  // ---------------- Markers Group ----------------
  var markerGroup = ui.add("panel", undefined, "Markers");
  markerGroup.orientation = "column";
  markerGroup.alignChildren = ["fill", "top"];
  markerGroup.margins = 10;

  var commentRow = markerGroup.add("group");
  commentRow.add("statictext", undefined, "Comment");
  var commentEdit = commentRow.add("edittext", undefined, "", { name: "comment" });
  commentEdit.characters = 20;
  var addMarkerBtn = markerGroup.add("button", undefined, "Add Marker", { name: "addMarker" });
  var delAllBtn = markerGroup.add("button", undefined, "Delete All Markers", { name: "delAll" });

  // ---------------- Export Group ----------------
  var exportGroup = ui.add("panel", undefined, "Export Frame");
  exportGroup.orientation = "column";
  exportGroup.alignChildren = ["fill", "top"];
  exportGroup.margins = 10;

  var pathRow = exportGroup.add("group");
  pathRow.add("statictext", undefined, "Path (.png)");
  var pathEdit = pathRow.add("edittext", undefined, "C:\\Temp\\frame.png", { name: "path" });
  pathEdit.characters = 30;

  var timeRow = exportGroup.add("group");
  timeRow.add("statictext", undefined, "Time (s)");
  var timeEdit = timeRow.add("edittext", undefined, "0", { name: "time" });
  timeEdit.characters = 6;

  var saveBtn = exportGroup.add("button", undefined, "Save Frame", { name: "saveFrame" });

  // Status line
  var status = ui.add("statictext", undefined, "Ready.", { name: "status" });
  status.alignment = ["fill", "top"];

  // ---------------- Handlers ----------------
  scaleBtn.onClick = function () {
    var comp = getComp();
    if (!comp) { setStatus("Select a composition first."); return; }
    var factor = parseFloat(scaleEdit.text);
    if (!(factor > 0)) { setStatus("Scale factor must be positive."); return; }
    try {
      app.run("comp.scale", { factor: factor });
      setStatus("Composition scaled by factor " + factor + ".");
    } catch (e) { setStatus("Scale failed: " + message(e)); }
  };

  cropLayerBtn.onClick = function () {
    var comp = getComp();
    if (!comp) { setStatus("Select a composition first."); return; }
    try { app.run("comp.cropToLayerBounds", {}); setStatus("Cropped to selected layer bounds."); } catch (e) { setStatus("Crop failed: " + message(e)); }
  };

  cropRoiBtn.onClick = function () {
    var comp = getComp();
    if (!comp) { setStatus("Select a composition first."); return; }
    try { app.run("comp.cropToRegionOfInterest", {}); setStatus("Cropped to region of interest."); } catch (e) { setStatus("Crop ROI failed: " + message(e)); }
  };

  setWaBtn.onClick = function () {
    var comp = getComp();
    if (!comp) { setStatus("Select a composition first."); return; }
    var start = parseFloat(waStart.text);
    var end = parseFloat(waEnd.text);
    var params = {};
    if (!isNaN(start)) params.start = start;
    if (!isNaN(end)) params.end = end;
    try { app.run("comp.workArea", params); setStatus("Work area set."); } catch (e) { setStatus("Set work area failed: " + message(e)); }
  };

  trimWaBtn.onClick = function () {
    var comp = getComp();
    if (!comp) { setStatus("Select a composition first."); return; }
    try { app.run("comp.trimToWorkArea", {}); setStatus("Comp trimmed to work area."); } catch (e) { setStatus("Trim failed: " + message(e)); }
  };

  addMarkerBtn.onClick = function () {
    var comp = getComp();
    if (!comp) { setStatus("Select a composition first."); return; }
    var comment = commentEdit.text;
    var params = {};
    if (comment) params.comment = comment;
    try { app.run("comp.addMarker", params); setStatus("Marker added."); } catch (e) { setStatus("Add marker failed: " + message(e)); }
  };

  delAllBtn.onClick = function () {
    var comp = getComp();
    if (!comp) { setStatus("Select a composition first."); return; }
    try { app.run("comp.deleteAllMarkers", {}); setStatus("All markers deleted."); } catch (e) { setStatus("Delete markers failed: " + message(e)); }
  };

  saveBtn.onClick = function () {
    var comp = getComp();
    if (!comp) { setStatus("Select a composition first."); return; }
    var path = pathEdit.text;
    var time = parseFloat(timeEdit.text);
    var params = { path: path };
    if (!isNaN(time)) params.time = time;
    try { app.run("comp.saveFrameAs", params); setStatus("Frame saved to " + path + "."); } catch (e) { setStatus("Save frame failed: " + message(e)); }
  };

  if (ui instanceof Window) ui.show(); else ui.layout.layout(true);
})(this);
