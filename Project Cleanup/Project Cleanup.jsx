// Project Cleanup.jsx: cleanup utility panel for EffectCraft.
// Clears caches and memory, removes unused footage, and deletes all markers in the active comp.

(function (thisObj) {
  var ui = thisObj instanceof Panel ? thisObj : new Window("palette", "Project Cleanup", undefined, { resizeable: true });
  ui.orientation = "column";
  ui.alignChildren = ["fill", "top"];
  ui.spacing = 8;
  ui.margins = 12;

  ui.add("statictext", undefined, "Cleanup utilities for caches, unused footage and markers.", { name: "info" });

  function getComp() {
    var proj = app.project;
    var comp = proj ? proj.activeItem : null;
    if (!comp || !(comp instanceof CompItem)) return null;
    return comp;
  }
  function setStatus(txt) { status.text = txt; }
  function msg(e) { return e && e.message ? e.message : String(e); }

  var cacheGroup = ui.add("panel", undefined, "Caches & Memory");
  cacheGroup.orientation = "column";
  cacheGroup.alignChildren = ["fill", "top"];
  cacheGroup.margins = 10;

  var purgeAllBtn = cacheGroup.add("button", undefined, "Purge All", { name: "purgeAll" });
  var purgeMemBtn = cacheGroup.add("button", undefined, "Purge Memory & Disk", { name: "purgeMem" });

  var projGroup = ui.add("panel", undefined, "Project Cleanup");
  projGroup.orientation = "column";
  projGroup.alignChildren = ["fill", "top"];
  projGroup.margins = 10;

  var removeUnusedBtn = projGroup.add("button", undefined, "Remove Unused Footage", { name: "removeUnused" });
  var delMarkersBtn = projGroup.add("button", undefined, "Delete All Markers", { name: "delMarkers" });

  var status = ui.add("statictext", undefined, "Ready.", { name: "status" });
  status.alignment = ["fill", "top"];

  purgeAllBtn.onClick = function () {
    try { app.run("edit.purge", { what: "all" }); setStatus("Purged all caches."); }
    catch (e) { setStatus("Purge failed: " + msg(e)); }
  };

  purgeMemBtn.onClick = function () {
    try { app.run("edit.purge", { what: "memoryAndDisk" }); setStatus("Purged memory and disk caches."); }
    catch (e) { setStatus("Purge failed: " + msg(e)); }
  };

  removeUnusedBtn.onClick = function () {
    try {
      var r = app.run("file.removeUnusedFootage", {});
      setStatus("Removed unused footage: " + (r && r.removed !== undefined ? r.removed : "done") + ".");
    } catch (e) { setStatus("Remove unused failed: " + msg(e)); }
  };

  delMarkersBtn.onClick = function () {
    var comp = getComp();
    if (!comp) { setStatus("Open a composition first."); return; }
    try { app.run("comp.deleteAllMarkers", {}); setStatus("Deleted all markers in " + comp.name + "."); }
    catch (e) { setStatus("Delete markers failed: " + msg(e)); }
  };

  if (ui instanceof Window) ui.show(); else ui.layout.layout(true);
})(this);
