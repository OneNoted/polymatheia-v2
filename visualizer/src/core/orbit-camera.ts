import {
  addVec3,
  clamp,
  crossVec3,
  lookAt,
  multiplyMat4,
  normalizeVec3,
  perspective,
  scaleVec3,
  subVec3,
  type Vec3,
  vec3,
} from "./math";

export class OrbitCamera {
  private readonly canvas: HTMLCanvasElement;
  private readonly projection = new Float32Array(16);
  private readonly view = new Float32Array(16);
  private readonly viewProjection = new Float32Array(16);
  private readonly worldUp: Vec3 = [0, 1, 0];

  private target: Vec3 = [0, 0, 0];
  private desiredTarget: Vec3 = [0, 0, 0];
  private distance = 58;
  private desiredDistance = 58;
  private yaw = 0.7;
  private desiredYaw = 0.7;
  private pitch = 0.55;
  private desiredPitch = 0.55;
  private pointerMode: "orbit" | "pan" | null = null;
  private lastPointer = { x: 0, y: 0 };

  private readonly handlePointerDown = (event: PointerEvent) => {
    if (event.button === 0 && !event.shiftKey) {
      this.pointerMode = "orbit";
    } else if (event.button === 1 || event.button === 2 || (event.button === 0 && event.shiftKey)) {
      this.pointerMode = "pan";
    } else {
      return;
    }

    this.lastPointer = { x: event.clientX, y: event.clientY };
    this.canvas.setPointerCapture(event.pointerId);
    event.preventDefault();
  };

  private readonly handlePointerMove = (event: PointerEvent) => {
    if (!this.pointerMode) {
      return;
    }

    const dx = event.clientX - this.lastPointer.x;
    const dy = event.clientY - this.lastPointer.y;
    this.lastPointer = { x: event.clientX, y: event.clientY };

    if (this.pointerMode === "orbit") {
      this.desiredYaw -= dx * 0.005;
      this.desiredPitch = clamp(this.desiredPitch - dy * 0.004, -1.35, 1.35);
    } else {
      this.pan(dx, dy);
    }
  };

  private readonly handlePointerUp = (event: PointerEvent) => {
    this.pointerMode = null;
    this.canvas.releasePointerCapture(event.pointerId);
  };

  private readonly handleWheel = (event: WheelEvent) => {
    this.desiredDistance = clamp(
      this.desiredDistance * Math.exp(event.deltaY * 0.001),
      8,
      180
    );
    event.preventDefault();
  };

  private readonly handleContextMenu = (event: MouseEvent) => {
    event.preventDefault();
  };

  constructor(canvas: HTMLCanvasElement) {
    this.canvas = canvas;
    this.attach();
  }

  dispose(): void {
    this.canvas.removeEventListener("pointerdown", this.handlePointerDown);
    this.canvas.removeEventListener("pointermove", this.handlePointerMove);
    this.canvas.removeEventListener("pointerup", this.handlePointerUp);
    this.canvas.removeEventListener("pointercancel", this.handlePointerUp);
    this.canvas.removeEventListener("wheel", this.handleWheel);
    this.canvas.removeEventListener("contextmenu", this.handleContextMenu);
  }

  setLookAt(position: Vec3, target: Vec3, animate: boolean): void {
    const offset = subVec3(position, target);
    const distance = Math.max(Math.hypot(offset[0], offset[1], offset[2]), 1e-3);
    const yaw = Math.atan2(offset[0], offset[2]);
    const pitch = Math.asin(clamp(offset[1] / distance, -0.999, 0.999));

    this.desiredTarget = [...target];
    this.desiredDistance = distance;
    this.desiredYaw = yaw;
    this.desiredPitch = clamp(pitch, -1.35, 1.35);

    if (!animate) {
      this.target = [...target];
      this.distance = distance;
      this.yaw = yaw;
      this.pitch = this.desiredPitch;
    }
  }

  update(dt: number, aspect: number): Float32Array {
    const smoothing = 1 - Math.exp(-dt * 12);
    this.yaw += (this.desiredYaw - this.yaw) * smoothing;
    this.pitch += (this.desiredPitch - this.pitch) * smoothing;
    this.distance += (this.desiredDistance - this.distance) * smoothing;
    this.target = [
      this.target[0] + (this.desiredTarget[0] - this.target[0]) * smoothing,
      this.target[1] + (this.desiredTarget[1] - this.target[1]) * smoothing,
      this.target[2] + (this.desiredTarget[2] - this.target[2]) * smoothing,
    ];

    const eye = this.getEye();
    perspective(this.projection, (55 * Math.PI) / 180, aspect, 0.1, 400);
    lookAt(this.view, eye, this.target, this.worldUp);
    multiplyMat4(this.viewProjection, this.projection, this.view);
    return this.viewProjection;
  }

  nudgeYaw(delta: number): void {
    this.desiredYaw += delta;
  }

  getPosition(): Vec3 {
    return this.getEye();
  }

  private attach(): void {
    this.canvas.addEventListener("pointerdown", this.handlePointerDown);
    this.canvas.addEventListener("pointermove", this.handlePointerMove);
    this.canvas.addEventListener("pointerup", this.handlePointerUp);
    this.canvas.addEventListener("pointercancel", this.handlePointerUp);
    this.canvas.addEventListener("wheel", this.handleWheel, { passive: false });
    this.canvas.addEventListener("contextmenu", this.handleContextMenu);
  }

  private getEye(): Vec3 {
    const cosPitch = Math.cos(this.pitch);
    return [
      this.target[0] + this.distance * cosPitch * Math.sin(this.yaw),
      this.target[1] + this.distance * Math.sin(this.pitch),
      this.target[2] + this.distance * cosPitch * Math.cos(this.yaw),
    ];
  }

  private pan(dx: number, dy: number): void {
    const eye = this.getEye();
    const forward = normalizeVec3(subVec3(this.target, eye));
    const right = normalizeVec3(crossVec3(forward, this.worldUp));
    const up = normalizeVec3(crossVec3(right, forward));
    const scale = this.distance * 0.0015;
    const delta = addVec3(scaleVec3(right, -dx * scale), scaleVec3(up, dy * scale));
    this.desiredTarget = addVec3(this.desiredTarget, delta);
  }
}
