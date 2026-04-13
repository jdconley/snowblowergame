import { useEffect, useRef, useState } from "react";

export type LocalInput = {
  heading: number;
  chute: number;
};

export function useDesktopInput(): { input: LocalInput; inputRef: React.RefObject<LocalInput> } {
  const [input, setInput] = useState<LocalInput>({ heading: 0, chute: 2 });
  const inputRef = useRef<LocalInput>(input);
  const keysDown = useRef(new Set<string>());

  useEffect(() => {
    function updateHeading(): void {
      const keys = keysDown.current;
      let heading = 0;
      if (keys.has("ArrowLeft") || keys.has("KeyA")) heading -= 1;
      if (keys.has("ArrowRight") || keys.has("KeyD")) heading += 1;
      setInput((current) => {
        if (current.heading === heading) return current;
        const next = { ...current, heading };
        inputRef.current = next;
        return next;
      });
    }

    function onKeyDown(event: KeyboardEvent): void {
      keysDown.current.add(event.code);

      setInput((current) => {
        if (event.code === "KeyQ" || event.code === "KeyZ") {
          const next = { ...current, chute: Math.max(0, current.chute - 1) };
          inputRef.current = next;
          return next;
        }

        if (event.code === "KeyE" || event.code === "KeyC") {
          const next = { ...current, chute: Math.min(4, current.chute + 1) };
          inputRef.current = next;
          return next;
        }

        return current;
      });

      updateHeading();
    }

    function onKeyUp(event: KeyboardEvent): void {
      keysDown.current.delete(event.code);
      updateHeading();
    }

    // Mouse-assisted style (GDD §11.3):
    // - mouse movement changes heading (movementX)
    // - left click rotates chute left
    // - right click rotates chute right
    function onMouseMove(event: MouseEvent): void {
      if (event.movementX === 0) return;
      const heading = event.movementX > 0 ? 1 : -1;
      setInput((current) => {
        if (current.heading === heading) return current;
        const next = { ...current, heading };
        inputRef.current = next;
        return next;
      });
    }

    function onMouseDown(event: MouseEvent): void {
      event.preventDefault();
      setInput((current) => {
        let next: LocalInput;
        if (event.button === 0) {
          // Left click — chute left
          next = { ...current, chute: Math.max(0, current.chute - 1) };
        } else if (event.button === 2) {
          // Right click — chute right
          next = { ...current, chute: Math.min(4, current.chute + 1) };
        } else {
          return current;
        }
        inputRef.current = next;
        return next;
      });
    }

    function onContextMenu(event: Event): void {
      event.preventDefault();
    }

    document.addEventListener("keydown", onKeyDown);
    document.addEventListener("keyup", onKeyUp);
    document.addEventListener("mousemove", onMouseMove);
    document.addEventListener("mousedown", onMouseDown);
    document.addEventListener("contextmenu", onContextMenu);

    return () => {
      document.removeEventListener("keydown", onKeyDown);
      document.removeEventListener("keyup", onKeyUp);
      document.removeEventListener("mousemove", onMouseMove);
      document.removeEventListener("mousedown", onMouseDown);
      document.removeEventListener("contextmenu", onContextMenu);
    };
  }, []);

  return { input, inputRef };
}
