/** Whether things may move: the wish of the person here, then the one of their computer. */
export const moves = () => document.documentElement.dataset.motion !== 'off' && !window.matchMedia('(prefers-reduced-motion: reduce)').matches;

export function setMoves(on: boolean) {
  localStorage.setItem('mde-motion', on ? 'on' : 'off');
  document.documentElement.dataset.motion = on ? 'on' : 'off';
}
