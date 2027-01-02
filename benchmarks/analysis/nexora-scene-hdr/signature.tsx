const X = [462, 658, 853, 1067, 1280, 1458];
export default function Signature({ t }: { t: number }) {
  const net = Math.min(1, Math.max(0, (t - 1.25) / 0.45));
  return <svg viewBox="0 0 1920 1080" style={{ position: 'absolute', inset: 0 }} fontFamily="Segoe UI" fontWeight={300} textAnchor="middle" fill="#e9f7fb">
    {[...'NEXORA'].map((l, i) => <text key={i} x={X[i]} y={560} fontSize={220} opacity={net}>{l}</text>)}
    <text x={960} y={700} fontSize={48} letterSpacing={4} fill="#35d6f0" opacity={Math.min(1, Math.max(0, (t - 1.7) / 0.4))}>Technology, refined.</text></svg>;
}
