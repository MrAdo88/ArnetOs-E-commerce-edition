/** One frame handle per mounted character. The view supplies visibility and motion preferences. */
export function createAvatarFrameLoop(
  draw: (deltaSeconds: number) => void,
  request: typeof requestAnimationFrame = requestAnimationFrame,
  cancel: typeof cancelAnimationFrame = cancelAnimationFrame,
) {
  let handle: number | null = null;
  let previous: number | null = null;
  let active = false;
  let disposed = false;

  function frame(now: number) {
    handle = null;
    if (!active) return;
    const elapsed = previous === null ? 0 : Math.max(0, (now - previous) / 1000);
    previous = now;
    draw(Math.min(elapsed, 0.1));
    if (active && handle === null) handle = request(frame);
  }

  function setActive(enabled: boolean) {
    if (disposed || active === enabled) return;
    active = enabled;
    previous = null;
    if (enabled) {
      handle = request(frame);
    } else if (handle !== null) {
      cancel(handle);
      handle = null;
    }
  }

  function dispose() {
    setActive(false);
    disposed = true;
  }

  return { setActive, dispose };
}
