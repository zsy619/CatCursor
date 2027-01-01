export const title = "Hide-pointer restore";

export const state = (v) => {
  if (!v.alive && v.hideCount > 0) return "Process dead, cursor hidden";
  if (!v.alive) return "Process dead, cursor visible";
  if (!v.running && v.hideCount > 0) return "Overlay stopped, cursor hidden";
  if (!v.running) return "Overlay stopped, cursor visible";
  if (v.wantPointerHidden && v.hideCount > 0) return "Overlay hiding cursor";
  if (v.wantPointerHidden) return "Overlay wants hide, cursor visible";
  if (v.hideCount > 0) return "Overlay running, cursor stuck hidden";
  return "Overlay running, cursor visible";
};

export const group = (v) => {
  if (!v.alive) return "dead";
  if (!v.running) return "stopped";
  if (v.wantPointerHidden) return "hiding";
  return "running";
};

export const colors = {
  dead: "orange",
  stopped: "blue",
  hiding: "purple",
  running: "teal",
};

export const step = (action) => {
  switch (action) {
    case "SetHidePointerOn":
      return "hide pointer turned on";
    case "SetHidePointerOff":
      return "hide pointer turned off";
    case "Start":
      return "overlay started";
    case "Stop":
      return "overlay stopped";
    case "Frame":
      return "overlay frame";
    case "ScanCovered":
      return "pointer cover changed";
    case "SetScript":
      return "script mode changed";
    case "ExternalShow":
      return "something else showed the cursor";
    case "Crash":
      return "process crashed";
    case "Launch":
      return "app launched";
    case "Quit":
      return "app quit";
    default:
      return action;
  }
};
