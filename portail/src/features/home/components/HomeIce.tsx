/** A block of ice seen from three quarters, lit from the upper left. */
export function HomeIce({ x, y, s, turn }: { x: number; y: number; s: number; turn: number }) {
  return (
    <g data-float transform={`translate(${x} ${y})`}>
      <g transform={`rotate(${turn}) scale(${s})`}>
        <path d="M0-50 46-24 0 2-46-24z" fill="#f4fdff" /><path d="M-46-24 0 2v54l-46-27z" fill="#9fdcec" /><path d="M46-24 0 2v54l46-27z" fill="#62b6d3" />
        <path d="M-34-22 0-41l13 7-34 19z" fill="#fff" /><path d="M-38-10-8 7v12l-30-18z" fill="#d9f5fb" opacity=".8" />
      </g>
    </g>
  );
}
