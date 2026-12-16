import { useEffect, useLayoutEffect, useRef } from "react";

/** Follows new lines unless the reader has scrolled up. */
export function Log({ lines }: { lines: string[] }) {
  const box = useRef<HTMLPreElement>(null);
  const following = useRef(true);

  function follow() {
    if (box.current && following.current) box.current.scrollTop = box.current.scrollHeight;
  }

  useLayoutEffect(() => {
    if (lines.length === 0) following.current = true;
    follow();
  }, [lines]);

  useEffect(() => {
    const observer = new ResizeObserver(follow);
    observer.observe(box.current!);
    return () => observer.disconnect();
  }, []);

  return (
    <pre
      ref={box}
      className="log"
      tabIndex={0}
      aria-label="Build log"
      onScroll={({ currentTarget: el }) => {
        following.current = el.scrollHeight - el.scrollTop - el.clientHeight < 24;
      }}
    >
      {lines.join("\n")}
    </pre>
  );
}
