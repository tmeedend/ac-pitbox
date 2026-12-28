// Framing the car in a part of the canvas (REFONTE§7.2): the sheet lays its
// name, its skins and its description over the scene, and the car has to hold
// whole in what is left.
import { FRAMING_DISTANCE, FRAMING_FOV } from "./tuning";

/** A part of the canvas, as shares of it (0 to 1). */
export interface CanvasShare {
  left: number;
  top: number;
  right: number;
  bottom: number;
}

export interface View {
  x: number;
  y: number;
  width: number;
  height: number;
}

/** The distance the framing settings ask for, in multiples of the model's
 * radius. The lens changes the perspective **without** changing the car's size
 * in the frame: the distance makes up for it, or the two sliders would step on
 * each other. */
export function framingDistance(zoom: number, fov: number): number {
  const compensation = Math.tan((FRAMING_FOV * Math.PI) / 360) / Math.tan((fov * Math.PI) / 360);
  return (FRAMING_DISTANCE * 100 * compensation) / zoom;
}

/** Width over height under which a frame cuts the car as it turns: that of
 * the sphere around it, seen from that distance. */
export function neededRatio(distance: number, fov: number): number {
  const half = 1 / Math.sqrt(Math.max(distance * distance - 1, 0.01));
  return half / Math.tan((fov * Math.PI) / 360);
}

/** The car fills less than half of its frame's height: a wide free part can be
 * looked at through a frame this much taller than it, and the car still holds
 * in it. */
const HEADROOM = 1.25;

/**
 * The frame the camera looks through, in pixels of the canvas: centred in the
 * free part, and flatter than it when it is too narrow for the car — which
 * makes the car smaller, the lens being set on the height.
 */
export function viewIn(width: number, height: number, free: CanvasShare | null, ratio: number): View {
  if (!free) return { x: 0, y: 0, width, height };
  const w = (free.right - free.left) * width;
  const h = Math.min((free.bottom - free.top) * height * HEADROOM, w / ratio);
  return {
    x: free.left * width,
    y: ((free.top + free.bottom) / 2) * height - h / 2,
    width: w,
    height: h,
  };
}
