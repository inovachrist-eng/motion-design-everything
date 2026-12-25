import { Lottie } from 'lottie-react';

// Lightweight inline Lottie vector pulse animation (emerald ring)
const PULSE_ANIMATION = {
  v: '5.7.4',
  fr: 30,
  ip: 0,
  op: 60,
  w: 64,
  h: 64,
  nm: 'Pulse',
  ddd: 0,
  assets: [],
  layers: [
    {
      ddd: 0,
      ind: 1,
      ty: 4,
      nm: 'Ring',
      sr: 1,
      ks: {
        o: {
          a: 1,
          k: [
            { t: 0, s: [90] },
            { t: 60, s: [0] },
          ],
        },
        p: { a: 0, k: [32, 32, 0] },
        s: {
          a: 1,
          k: [
            { t: 0, s: [35, 35, 100] },
            { t: 60, s: [115, 115, 100] },
          ],
        },
      },
      shapes: [
        { ty: 'el', p: { a: 0, k: [0, 0] }, s: { a: 0, k: [40, 40] } },
        { ty: 'st', c: { a: 0, k: [0.06, 0.72, 0.5, 1] }, o: { a: 0, k: 100 }, w: { a: 0, k: 4 } },
      ],
      ip: 0,
      op: 60,
      st: 0,
    },
  ],
};

export function LottiePulse({ size = 24 }: { size?: number }) {
  return (
    <div style={{ width: size, height: size }} aria-hidden="true">
      <Lottie src={PULSE_ANIMATION} autoplay loop />
    </div>
  );
}
